// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

#![cfg(feature = "perception-results")]

mod common;

mod media {
    include!("../src/generated/cairn.media.v1.rs");
}

mod perception {
    include!("../src/generated/cairn.perception.v1.rs");
}

use cairn_perception::PerceptionError;
use common::iceoryx_server::{MockIceoryxServer, MockResponse};
use common::{
    MockFramePayload, PixelFormat, ReplyStatus, connect_test_session, error_payload, payload,
};
use std::time::Duration;

#[tokio::test]
async fn receives_frame_bytes_after_initial_connection_failure() {
    let session_id = "8c5cf176-92ef-4c2a-a635-f315359ec430";
    let expected = [10, 20, 30, 40, 50, 60];
    let payload = payload(
        Some(MockFramePayload {
            width: 2,
            height: 1,
            format: PixelFormat::RGB8,
            bytes: &expected,
        }),
        None,
    );
    let (session, grpc_server) = connect_test_session(session_id).await;
    let first = session.get_result(true, Duration::from_secs(2)).await;
    assert!(matches!(
        first,
        Err(PerceptionError::Transport(message)) if message.contains("RequestResponseOpenError::DoesNotExist")
    ));

    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("frame request failed");
    let frame = response.frame.expect("response must contain a frame");

    assert_eq!(frame.bytes(), expected);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn receives_frame_dimensions() {
    let session_id = "684c99a2-f15b-42b0-823e-710c172acb5a";
    let payload = payload(
        Some(MockFramePayload {
            width: 3,
            height: 2,
            format: PixelFormat::Gray8,
            bytes: &[10, 20, 30, 40, 50, 60],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("frame request failed");
    let frame = response.frame.expect("response must contain a frame");

    assert_eq!(frame.width(), 3);
    assert_eq!(frame.height(), 2);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn receives_frame_pixel_format() {
    let session_id = "fac282e8-538d-4a52-9f91-ad6b9dca0cf3";
    let payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat::BGR8,
            bytes: &[10, 20, 30],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("frame request failed");
    let frame = response.frame.expect("response must contain a frame");

    assert_eq!(frame.pixel_format(), "BGR");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn retained_frame_remains_readable_after_next_response() {
    let session_id = "1729b36c-9cf1-40cd-b623-4dfc9fb0f93a";
    let first_bytes = [10, 20, 30];
    let second_bytes = [40, 50, 60];
    let first_payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat::RGB8,
            bytes: &first_bytes,
        }),
        None,
    );
    let second_payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat::RGB8,
            bytes: &second_bytes,
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(
        session_id,
        &[
            MockResponse::Payload(first_payload),
            MockResponse::Payload(second_payload),
        ],
    );
    let (session, grpc_server) = connect_test_session(session_id).await;

    let first_response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("first frame request failed");
    let first_frame = first_response
        .frame
        .expect("first response must contain a frame");
    let second_response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("second frame request failed");
    let second_frame = second_response
        .frame
        .expect("second response must contain a frame");

    assert_eq!(first_frame.bytes(), first_bytes);
    assert_eq!(second_frame.bytes(), second_bytes);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn returns_none_when_response_has_no_frame() {
    let session_id = "4026c251-b831-41d4-8622-ab8edf2c7485";
    let payload = payload(None, None);
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("result request failed");

    assert!(response.frame.is_none());

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn returns_none_when_result_packet_is_absent() {
    let session_id = "d10aad9a-c944-4cb4-b70d-f1759b23d943";
    let payload = payload(None, None);
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(false, Duration::from_secs(2))
        .await
        .expect("result request failed");

    assert!(response.results.is_none());

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_malformed_result_packet() {
    let session_id = "bf4bceea-141d-4d7d-bf06-c395927d2481";
    let payload = payload(None, Some(&[0xff, 0x13, 0x37, 0xde, 0xad, 0xbe, 0xef]));
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(false, Duration::from_secs(2)).await;

    assert!(matches!(response, Err(PerceptionError::InvalidResponse(_))));

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn receives_result_packet() {
    let session_id = "17d34ac3-5b7c-4830-b27a-9eeb98c2440d";
    let packet = common::box_detection_result(0.875);
    let payload = payload(None, Some(&packet));
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(false, Duration::from_secs(2))
        .await
        .expect("result request failed");

    let entries = response.results.unwrap().into_entries();
    let [cairn_perception::PerceptionPayload::BoxDetections(decoded)] = entries.as_slice() else {
        panic!("expected one box detection payload");
    };
    assert_eq!(decoded.detections.as_ref().unwrap()[0].confidence, 0.875);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn receives_frame_and_result_together() {
    let session_id = "be2d5023-87c4-4c05-b7dd-cad6416c058f";
    let frame = MockFramePayload {
        width: 1,
        height: 1,
        format: PixelFormat::RGB8,
        bytes: &[10, 20, 30],
    };
    let packet = common::box_detection_result(0.875);
    let payload = payload(Some(frame), Some(&packet));
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("result request failed");

    assert_eq!(response.frame.unwrap().bytes(), &[10, 20, 30]);
    let entries = response.results.unwrap().into_entries();
    let [cairn_perception::PerceptionPayload::BoxDetections(decoded)] = entries.as_slice() else {
        panic!("expected one box detection payload");
    };
    assert_eq!(decoded.detections.as_ref().unwrap()[0].confidence, 0.875);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_response_with_truncated_root_offset() {
    let session_id = "413ee7fa-6191-4ad1-a8b2-f271727032ba";
    let payload = vec![0, 0, 0];
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert!(message.contains("out of bounds"), "{message}");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_response_with_root_offset_out_of_bounds() {
    let session_id = "653418c0-89b4-436c-a558-488669f0a022";
    let payload = 1024_u32.to_le_bytes().to_vec();
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert!(message.contains("out of bounds"), "{message}");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_frame_with_unrecognized_pixel_format() {
    let session_id = "724dff78-ad95-48c9-a4da-dcd52dd1d368";
    let payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat(255),
            bytes: &[10, 20, 30],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert_eq!(
        message,
        "perception response has an unrecognized pixel format"
    );

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_frame_with_too_few_bytes() {
    let session_id = "9c1b832e-8d13-4b05-9e81-570203f09d35";
    let payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat::RGB8,
            bytes: &[10, 20],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert_eq!(message, "frame byte length mismatch: 1x1 RGB8 with 2 bytes");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_frame_with_too_many_bytes() {
    let session_id = "a69da0a8-72bf-4721-9cb0-b17ed041f83b";
    let payload = payload(
        Some(MockFramePayload {
            width: 1,
            height: 1,
            format: PixelFormat::RGB8,
            bytes: &[10, 20, 30, 40],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert_eq!(message, "frame byte length mismatch: 1x1 RGB8 with 4 bytes");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn rejects_frame_dimensions_that_overflow() {
    let session_id = "bb1f04cf-26cd-4724-8c94-d763af73cb10";
    let payload = payload(
        Some(MockFramePayload {
            width: u32::MAX,
            height: u32::MAX,
            format: PixelFormat::RGBA8,
            bytes: &[10, 20, 30, 40],
        }),
        None,
    );
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("malformed response must fail");
    let PerceptionError::InvalidResponse(message) = error else {
        panic!("expected InvalidResponse, got {error}");
    };
    assert_eq!(
        message,
        "frame byte length mismatch: 4294967295x4294967295 RGBA8 with 4 bytes"
    );

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn returns_error_when_server_reports_not_ready() {
    let session_id = "da64b780-52a7-44dc-8f13-e3e893012aa0";
    let payload = error_payload(ReplyStatus::NotReady, "no sample available");
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session.get_result(true, Duration::from_secs(2)).await;

    let error = response.err().expect("NotReady response must fail");
    let PerceptionError::Rpc(message) = error else {
        panic!("expected Rpc, got {error}");
    };
    assert_eq!(
        message,
        "perception result failed: NotReady: no sample available"
    );

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn times_out_when_server_does_not_respond() {
    let session_id = "ebc5d145-4622-4afb-903d-d1d534205a6c";
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::NoResponse]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = tokio::time::timeout(
        Duration::from_secs(2),
        session.get_result(true, Duration::from_millis(100)),
    )
    .await
    .expect("result request must respect its timeout");

    let error = response.err().expect("unanswered request must fail");
    let PerceptionError::Transport(message) = error else {
        panic!("expected Transport, got {error}");
    };
    assert_eq!(message, "timed out waiting for perception result");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn can_receive_frame_after_previous_request_times_out() {
    let session_id = "f195ec9c-bca0-454d-a8e4-10fd26c3617a";
    let expected = [10, 20, 30];
    let frame = MockFramePayload {
        width: 1,
        height: 1,
        format: PixelFormat::RGB8,
        bytes: &expected,
    };
    let payload = payload(Some(frame), None);
    let iceoryx_server = MockIceoryxServer::start(
        session_id,
        &[MockResponse::NoResponse, MockResponse::Payload(payload)],
    );
    let (session, grpc_server) = connect_test_session(session_id).await;

    let first_response = tokio::time::timeout(
        Duration::from_secs(2),
        session.get_result(true, Duration::from_millis(100)),
    )
    .await
    .expect("first request must respect its timeout");
    let second_response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("request after timeout must succeed");
    let frame = second_response
        .frame
        .expect("response must contain a frame");

    let error = first_response.err().expect("first request must time out");
    let PerceptionError::Transport(message) = error else {
        panic!("expected Transport, got {error}");
    };
    assert_eq!(message, "timed out waiting for perception result");
    assert_eq!(frame.bytes(), expected);

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn concurrent_first_requests_share_one_client() {
    let session_id = "68519a20-9178-42cc-8a27-a8ba42f31180";
    let response = MockResponse::Payload(payload(None, None));
    let responses = [response.clone(), response];
    let iceoryx_server = MockIceoryxServer::start(session_id, &responses);
    let (session, grpc_server) = connect_test_session(session_id).await;
    let cloned = session.clone();
    let timeout = Duration::from_secs(2);

    tokio::try_join!(
        session.get_result(true, timeout),
        cloned.get_result(false, timeout),
    )
    .expect("both requests should succeed with one available client slot");

    let mut requests = iceoryx_server.finish().await;
    requests.sort();
    assert_eq!(requests, [false, true]);
    grpc_server.stop().await;
}

#[tokio::test]
async fn forwards_include_frame() {
    let session_id = "3531631a-7d19-428f-bcaf-c8bb9e5d80ce";
    let responses = [
        MockResponse::Payload(payload(None, None)),
        MockResponse::Payload(payload(None, None)),
    ];
    let iceoryx_server = MockIceoryxServer::start(session_id, &responses);
    let (session, grpc_server) = connect_test_session(session_id).await;

    for include_frame in [true, false] {
        session
            .get_result(include_frame, Duration::from_secs(2))
            .await
            .expect("result request failed");
    }
    let requests = iceoryx_server.finish().await;

    assert_eq!(requests, [true, false]);

    grpc_server.stop().await;
}
