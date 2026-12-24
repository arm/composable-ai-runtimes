// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use crate::perception_inference_result::{PerceptionInferenceResult, PixelFormat, ReplyStatus};
use crate::{PerceptionError, PerceptionResult};
use iceoryx2::response::Response;
use iceoryx2::service::ipc_threadsafe;

/// A single shared-memory response from a perception session.
pub struct PerceptionResponse {
    /// Decoded inference results, if supplied.
    pub results: Option<PerceptionResult>,
    /// The requested frame, if supplied.
    pub frame: Option<PerceptionFrame>,
}

/// A read-only frame that holds its shared-memory buffer until dropped.
pub struct PerceptionFrame {
    response: Response<ipc_threadsafe::Service, [u8], ()>,
}

impl PerceptionResponse {
    pub(crate) fn from_response(
        response: Response<ipc_threadsafe::Service, [u8], ()>,
    ) -> Result<Self, PerceptionError> {
        let result = flatbuffers::root::<PerceptionInferenceResult<'_>>(response.payload())
            .map_err(|error| PerceptionError::InvalidResponse(error.to_string()))?;
        if result.status() != ReplyStatus::Ok {
            return Err(PerceptionError::Rpc(format!(
                "perception result failed: {:?}: {}",
                result.status(),
                result.error_message().unwrap_or_default()
            )));
        }
        let results = result
            .opk_result_packet()
            .map(|packet| PerceptionResult::decode(packet.bytes()))
            .transpose()
            .map_err(|error| PerceptionError::InvalidResponse(error.to_string()))?;
        let frame = match result.frame() {
            Some(frame) => {
                let channels = channels_for_format(frame.format())?;
                validate_frame_size(frame, channels)?;
                Some(PerceptionFrame { response })
            }
            None => None,
        };
        Ok(Self { results, frame })
    }
}

impl PerceptionFrame {
    /// Number of channels per pixel.
    pub fn channels(&self) -> u32 {
        let result = flatbuffers::root::<PerceptionInferenceResult<'_>>(self.response.payload())
            .expect("PerceptionFrame must contain a valid FlatBuffer");
        let frame = result
            .frame()
            .expect("PerceptionFrame response must contain a frame");
        channels_for_format(frame.format())
            .expect("PerceptionFrame must contain a recognized pixel format")
    }

    /// Frame width in pixels.
    pub fn width(&self) -> u32 {
        flatbuffers::root::<PerceptionInferenceResult<'_>>(self.response.payload())
            .expect("PerceptionFrame must contain a valid FlatBuffer")
            .frame()
            .expect("PerceptionFrame response must contain a frame")
            .width()
    }
    /// Frame height in pixels.
    pub fn height(&self) -> u32 {
        flatbuffers::root::<PerceptionInferenceResult<'_>>(self.response.payload())
            .expect("PerceptionFrame must contain a valid FlatBuffer")
            .frame()
            .expect("PerceptionFrame response must contain a frame")
            .height()
    }
    /// Channel order or grayscale format of the pixels.
    pub fn pixel_format(&self) -> &str {
        let format = flatbuffers::root::<PerceptionInferenceResult<'_>>(self.response.payload())
            .expect("PerceptionFrame must contain a valid FlatBuffer")
            .frame()
            .expect("PerceptionFrame response must contain a frame")
            .format();
        match format {
            PixelFormat::RGB8 => "RGB",
            PixelFormat::BGR8 => "BGR",
            PixelFormat::RGBA8 => "RGBA",
            PixelFormat::BGRA8 => "BGRA",
            PixelFormat::Gray8 => "GRAY",
            _ => format
                .variant_name()
                .expect("PerceptionFrame must contain a recognized pixel format"),
        }
    }
    /// Packed pixel bytes in row order.
    pub fn bytes(&self) -> &[u8] {
        flatbuffers::root::<PerceptionInferenceResult<'_>>(self.response.payload())
            .expect("PerceptionFrame must contain a valid FlatBuffer")
            .frame()
            .expect("PerceptionFrame response must contain a frame")
            .data()
            .bytes()
    }
}

impl AsRef<[u8]> for PerceptionFrame {
    fn as_ref(&self) -> &[u8] {
        self.bytes()
    }
}

fn validate_frame_size(
    frame: crate::perception_inference_result::Frame<'_>,
    channels: u32,
) -> Result<(), PerceptionError> {
    let expected_size = u64::from(frame.width())
        .checked_mul(u64::from(frame.height()))
        .and_then(|pixels| pixels.checked_mul(u64::from(channels)))
        .and_then(|bytes| usize::try_from(bytes).ok());
    if expected_size != Some(frame.data().len()) {
        return Err(PerceptionError::InvalidResponse(format!(
            "frame byte length mismatch: {}x{} {:?} with {} bytes",
            frame.width(),
            frame.height(),
            frame.format(),
            frame.data().len()
        )));
    }
    Ok(())
}

fn channels_for_format(format: PixelFormat) -> Result<u32, PerceptionError> {
    Ok(match format {
        PixelFormat::Gray8 => 1,
        PixelFormat::RGB8 | PixelFormat::BGR8 => 3,
        PixelFormat::RGBA8 | PixelFormat::BGRA8 => 4,
        _ => {
            return Err(PerceptionError::InvalidResponse(
                "perception response has an unrecognized pixel format".into(),
            ));
        }
    })
}
