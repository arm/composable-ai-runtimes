// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use super::mock_perception_service;

pub async fn connect_test_session(
    id: &str,
) -> (
    cairn_perception::PerceptionSession,
    mock_perception_service::MockServerHandle,
) {
    let server = mock_perception_service::start_mock_server().await;
    server.set_get_response_for_existing_session(
        mock_perception_service::MockGetResponse::Success(crate::perception::PerceptionSession {
            id: id.to_owned(),
            ..Default::default()
        }),
    );
    let mut client = cairn_perception::Perception::connect(Some(server.endpoint().to_owned()))
        .await
        .expect("failed to connect to mock perception service");
    let session = client
        .get_session(id)
        .await
        .expect("failed to obtain test session");
    (session, server)
}
