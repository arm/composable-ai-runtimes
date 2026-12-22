// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

mod box_detection_result;
mod frame_payload;
pub mod iceoryx_server;
mod session;

#[allow(dead_code)]
#[path = "../../src/mock_perception_service.rs"]
mod mock_perception_service;

pub use box_detection_result::box_detection_result;
pub use frame_payload::{MockFramePayload, PixelFormat, ReplyStatus, error_payload, payload};
pub use session::connect_test_session;
