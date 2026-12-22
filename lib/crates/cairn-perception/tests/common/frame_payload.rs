// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[allow(dead_code, unused_imports, clippy::all, mismatched_lifetime_syntaxes)]
#[path = "../../src/generated/inference_result/perception_inference_result_generated.rs"]
mod inference_result_generated;

use inference_result_generated::perception_service::generated::inference_result::v_1::{
    Frame, FrameArgs, PerceptionInferenceResult, PerceptionInferenceResultArgs, SampleInfo,
    SampleInfoArgs,
};

pub use inference_result_generated::perception_service::generated::inference_result::v_1::PixelFormat;
pub use inference_result_generated::perception_service::generated::inference_result::v_1::ReplyStatus;

pub struct MockFramePayload<'a> {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    pub bytes: &'a [u8],
}

pub fn payload(frame: Option<MockFramePayload<'_>>, opk_result_packet: Option<&[u8]>) -> Vec<u8> {
    let mut builder = flatbuffers::FlatBufferBuilder::new();
    let frame = frame.map(|frame| {
        let data = builder.create_vector(frame.bytes);
        Frame::create(
            &mut builder,
            &FrameArgs {
                format: frame.format,
                width: frame.width,
                height: frame.height,
                data: Some(data),
            },
        )
    });
    let packet = opk_result_packet.map(|bytes| builder.create_vector(bytes));
    let sample = SampleInfo::create(&mut builder, &SampleInfoArgs { pts_ns: Some(0) });
    let response = PerceptionInferenceResult::create(
        &mut builder,
        &PerceptionInferenceResultArgs {
            status: ReplyStatus::Ok,
            sample: Some(sample),
            opk_result_packet: packet,
            frame,
            ..Default::default()
        },
    );
    builder.finish(response, None);
    builder.finished_data().to_vec()
}

pub fn error_payload(status: ReplyStatus, message: &str) -> Vec<u8> {
    let mut builder = flatbuffers::FlatBufferBuilder::new();
    let error_message = builder.create_string(message);
    let response = PerceptionInferenceResult::create(
        &mut builder,
        &PerceptionInferenceResultArgs {
            status,
            error_message: Some(error_message),
            ..Default::default()
        },
    );
    builder.finish(response, None);
    builder.finished_data().to_vec()
}
