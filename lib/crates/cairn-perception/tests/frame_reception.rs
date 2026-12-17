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
    PixelFormat, ReplyStatus, connect_test_session, error_payload, frame_payload,
    payload_without_frame,
};
use std::time::Duration;

#[tokio::test]
async fn receives_frame_bytes() {
    let session_id = "8c5cf176-92ef-4c2a-a635-f315359ec430";
    let expected = [10, 20, 30, 40, 50, 60];
    let payload = frame_payload(2, 1, PixelFormat::RGB8, &expected);
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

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
    let payload = frame_payload(3, 2, PixelFormat::Gray8, &[10, 20, 30, 40, 50, 60]);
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
    let payload = frame_payload(1, 1, PixelFormat::BGR8, &[10, 20, 30]);
    let iceoryx_server = MockIceoryxServer::start(session_id, &[MockResponse::Payload(payload)]);
    let (session, grpc_server) = connect_test_session(session_id).await;

    let response = session
        .get_result(true, Duration::from_secs(2))
        .await
        .expect("frame request failed");
    let frame = response.frame.expect("response must contain a frame");

    assert_eq!(frame.pixel_format(), "BGR8");

    iceoryx_server.finish().await;
    grpc_server.stop().await;
}

#[tokio::test]
async fn retained_frame_remains_readable_after_next_response() {
    let session_id = "1729b36c-9cf1-40cd-b623-4dfc9fb0f93a";
    let first_bytes = [10, 20, 30];
    let second_bytes = [40, 50, 60];
    let first_payload = frame_payload(1, 1, PixelFormat::RGB8, &first_bytes);
    let second_payload = frame_payload(1, 1, PixelFormat::RGB8, &second_bytes);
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
    let payload = payload_without_frame();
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
    let payload = frame_payload(1, 1, PixelFormat(255), &[10, 20, 30]);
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
    let payload = frame_payload(1, 1, PixelFormat::RGB8, &[10, 20]);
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
    let payload = frame_payload(1, 1, PixelFormat::RGB8, &[10, 20, 30, 40]);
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
    let payload = frame_payload(u32::MAX, u32::MAX, PixelFormat::RGBA8, &[10, 20, 30, 40]);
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
    let payload = frame_payload(1, 1, PixelFormat::RGB8, &expected);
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
async fn forwards_include_frame() {
    let session_id = "3531631a-7d19-428f-bcaf-c8bb9e5d80ce";
    let responses = [
        MockResponse::Payload(payload_without_frame()),
        MockResponse::Payload(payload_without_frame()),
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
