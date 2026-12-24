// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use iceoryx2::port::server::Server;
use iceoryx2::prelude::{NodeBuilder, ServiceName, ipc_threadsafe};
use std::collections::VecDeque;

#[derive(Clone)]
pub enum MockResponse {
    Payload(Vec<u8>),
    NoResponse,
}

type FrameServer = Server<ipc_threadsafe::Service, bool, (), [u8], ()>;

pub struct MockIceoryxServer {
    task: tokio::task::JoinHandle<(FrameServer, Vec<bool>)>,
}

impl MockIceoryxServer {
    pub fn start(id: &str, responses: &[MockResponse]) -> Self {
        assert!(
            !responses.is_empty(),
            "test Iceoryx server requires at least one response"
        );
        let response_capacity = responses
            .iter()
            .map(|response| match response {
                MockResponse::Payload(payload) => payload.len(),
                MockResponse::NoResponse => 0,
            })
            .max()
            .expect("responses must not be empty")
            .max(1);
        let node = NodeBuilder::new()
            .create::<ipc_threadsafe::Service>()
            .expect("failed to create test Iceoryx node");
        let name = ServiceName::new(id).expect("invalid test Iceoryx service name");
        let service = node
            .service_builder(&name)
            .request_response::<bool, [u8]>()
            .max_clients(1)
            .create()
            .expect("failed to create test Iceoryx service");
        let server = service
            .server_builder()
            .initial_max_slice_len(response_capacity)
            .create()
            .expect("failed to create test Iceoryx server");
        let mut responses = VecDeque::from(responses.to_vec());
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                loop {
                    if let Some(request) =
                        server.receive().expect("failed to receive Iceoryx request")
                    {
                        requests.push(*request.payload());
                        let response = responses.pop_front().expect("response must be queued");
                        if let MockResponse::Payload(payload) = response {
                            let response = request
                                .loan_slice_uninit(payload.len())
                                .expect("failed to loan Iceoryx response buffer");
                            response
                                .write_from_slice(&payload)
                                .send()
                                .expect("failed to send Iceoryx response");
                        }
                        if responses.is_empty() {
                            break;
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                }
            })
            .await
            .expect("timed out waiting for test Iceoryx requests");
            (server, requests)
        });
        Self { task }
    }

    pub async fn finish(mut self) -> Vec<bool> {
        let (_server, requests) = (&mut self.task).await.expect("test Iceoryx server failed");
        requests
    }
}

impl Drop for MockIceoryxServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}
