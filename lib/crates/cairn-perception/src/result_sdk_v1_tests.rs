// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use super::{PerceptionResult, PerceptionResultError};

#[test]
fn decode_accepts_exact_and_same_major_sdk_versions() {
    let expected = open_perception_kit_v1::OPEN_PERCEPTION_KIT_VERSION.as_bytes();
    for version in ["1.0.0", "1.1.0", "1.0.1"] {
        let mut packet = open_perception_kit_v1::Envelope::new().serialize();
        let offset = packet
            .windows(expected.len())
            .position(|window| window == expected)
            .expect("packet must contain its producer SDK version");
        packet[offset..offset + expected.len()].copy_from_slice(version.as_bytes());

        let result = PerceptionResult::decode(&packet);

        assert!(result.is_ok());
    }
}

#[test]
fn decode_rejects_sdk_v1_name_mismatch() {
    let sdk_name = open_perception_kit_v1::OPEN_PERCEPTION_KIT_NAME.as_bytes();
    let mut packet = open_perception_kit_v1::Envelope::new().serialize();
    let offset = packet
        .windows(sdk_name.len())
        .position(|window| window == sdk_name)
        .expect("packet must contain its producer SDK name");
    packet[offset..offset + sdk_name.len()].copy_from_slice(b"open_perception_kix");

    let result = PerceptionResult::decode(&packet);

    assert!(matches!(
        result,
        Err(PerceptionResultError::UnexpectedProducer { .. })
    ));
}

#[test]
fn decode_rejects_sdk_v1_version_mismatch() {
    let sdk_version = open_perception_kit_v1::OPEN_PERCEPTION_KIT_VERSION.as_bytes();
    let mut packet = open_perception_kit_v1::Envelope::new().serialize();
    let offset = packet
        .windows(sdk_version.len())
        .position(|window| window == sdk_version)
        .expect("packet must contain its producer SDK version");
    packet[offset..offset + sdk_version.len()].copy_from_slice(b"2.0.0");

    let result = PerceptionResult::decode(&packet);

    assert!(matches!(
        result,
        Err(PerceptionResultError::UnsupportedProducerVersion { .. })
    ));
}
