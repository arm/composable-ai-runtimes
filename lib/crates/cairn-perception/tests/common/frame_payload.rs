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

pub fn frame_payload(width: u32, height: u32, format: PixelFormat, bytes: &[u8]) -> Vec<u8> {
    let mut builder = flatbuffers::FlatBufferBuilder::new();
    let data = builder.create_vector(bytes);
    let frame = Frame::create(
        &mut builder,
        &FrameArgs {
            format,
            width,
            height,
            data: Some(data),
        },
    );
    let sample = SampleInfo::create(&mut builder, &SampleInfoArgs { pts_ns: Some(0) });
    let response = PerceptionInferenceResult::create(
        &mut builder,
        &PerceptionInferenceResultArgs {
            status: ReplyStatus::Ok,
            sample: Some(sample),
            frame: Some(frame),
            ..Default::default()
        },
    );
    builder.finish(response, None);
    builder.finished_data().to_vec()
}

pub fn payload_without_frame() -> Vec<u8> {
    let mut builder = flatbuffers::FlatBufferBuilder::new();
    let sample = SampleInfo::create(&mut builder, &SampleInfoArgs { pts_ns: Some(0) });
    let response = PerceptionInferenceResult::create(
        &mut builder,
        &PerceptionInferenceResultArgs {
            status: ReplyStatus::Ok,
            sample: Some(sample),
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
