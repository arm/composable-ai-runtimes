// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

#![warn(missing_docs)]
//! Client types for querying the Cairn Perception service.

mod client;
mod model_result;
#[cfg(not(feature = "opk-sdk-v1"))]
mod model_result_types_v0;
#[cfg(feature = "opk-sdk-v1")]
mod model_result_types_v1;
/// Debug output configuration.
pub mod output;
/// Perception result payload decoding.
pub mod result;
// Compile the shared contract now; the transport client will consume it later.
#[allow(dead_code, unused_imports)]
mod perception_inference_result;
#[cfg(feature = "perception-results")]
mod perception_response;
mod session;
mod source_configuration;
mod validation_result;
/// Perception workflow construction.
pub mod workflow;

pub use client::{Perception, PerceptionError};
#[cfg(feature = "perception-results")]
pub use perception_response::{PerceptionFrame, PerceptionResponse};
pub use result::{
    DecodedEnvelopeContext, ExternalPayload, MalformedKnownPayload, PerceptionPayload,
    PerceptionResult, PerceptionResultError, UnknownPayload,
};
pub use session::{
    DebugPorts, PerceptionSession, SessionSnapshot, SessionState, SessionStatus, SessionTopics,
    StatusInfo,
};
pub use validation_result::{
    ResolvedStage, ResolvedStageRole, ValidationIssue, ValidationResult, ValidationSeverity,
};

pub(crate) mod media {
    include!("generated/cairn.media.v1.rs");
}

pub(crate) mod perception {
    include!("generated/cairn.perception.v1.rs");
}

#[cfg(test)]
mod client_tests;
#[cfg(test)]
mod mock_perception_service;
#[cfg(all(test, feature = "opk-sdk-v1"))]
mod result_sdk_v1_tests;
#[cfg(all(test, not(feature = "opk-sdk-v1")))]
mod result_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod source_configuration_tests;
#[cfg(test)]
mod test_helpers;
#[cfg(test)]
mod validation_result_tests;
#[cfg(test)]
mod workflow_tests;
