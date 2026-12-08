// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[allow(clippy::all, mismatched_lifetime_syntaxes)]
#[path = "generated/inference_result/perception_inference_result_generated.rs"]
mod generated;

pub(crate) use generated::perception_service::generated::inference_result::v_1::{
    Frame, PerceptionInferenceResult, PixelFormat, ReplyStatus, SampleInfo,
};

pub(crate) const SCHEMA: &[u8] =
    include_bytes!("generated/inference_result/perception_inference_result.bfbs");
