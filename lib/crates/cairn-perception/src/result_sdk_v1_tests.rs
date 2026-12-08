// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use open_perception_kit_v1::Envelope;
use open_perception_kit_v1::fb::open_perception_kit::metadata as opk;

use super::{PerceptionPayload, PerceptionResult, PerceptionResultError};
use crate::result::{BoundingBox, BoxDetection, BoxDetections, CoordinateUnits};

#[test]
fn decode_accepts_exact_and_same_major_sdk_versions() {
    let expected = open_perception_kit_v1::OPEN_PERCEPTION_KIT_VERSION.as_bytes();
    for version in ["1.0.0", "1.1.0", "1.0.1"] {
        let packet = packet_with_replaced_bytes(expected, version.as_bytes());

        let result = PerceptionResult::decode(&packet);

        assert!(result.is_ok());
    }
}

#[test]
fn decode_rejects_sdk_v1_name_mismatch() {
    let sdk_name = open_perception_kit_v1::OPEN_PERCEPTION_KIT_NAME.as_bytes();
    let packet = packet_with_replaced_bytes(sdk_name, b"open_perception_kix");

    let result = PerceptionResult::decode(&packet);

    assert!(matches!(
        result,
        Err(PerceptionResultError::UnexpectedProducer { .. })
    ));
}

#[test]
fn decode_rejects_sdk_v1_version_mismatch() {
    let sdk_version = open_perception_kit_v1::OPEN_PERCEPTION_KIT_VERSION.as_bytes();
    let packet = packet_with_replaced_bytes(sdk_version, b"2.0.0");

    let result = PerceptionResult::decode(&packet);

    assert!(matches!(
        result,
        Err(PerceptionResultError::UnsupportedProducerVersion { .. })
    ));
}

fn packet_with_replaced_bytes(old: &[u8], new: &[u8]) -> Vec<u8> {
    let mut packet = Envelope::new().serialize();
    let offset = packet.windows(old.len()).position(|bytes| bytes == old);
    let offset = offset.expect("missing producer SDK bytes");
    packet[offset..offset + old.len()].copy_from_slice(new);
    packet
}

fn decode_boxes(payload: opk::BoxDetectionsT) -> BoxDetections {
    let mut envelope = Envelope::new();
    envelope.add(payload);
    let result = PerceptionResult::decode(&envelope.serialize()).expect("packet should decode");
    let PerceptionPayload::BoxDetections(boxes) = result.into_entries().pop().expect("box payload")
    else {
        panic!("expected box detections");
    };
    boxes
}

#[test]
fn decode_preserves_box_metadata_and_geometry() {
    let mut object = opk::ObjectMetaT::default();
    object.id = 7;
    object.parent_id = 3;
    object.creation_ts_ns = 42;
    let mut layer = opk::LayerInfoT::default();
    layer.model = Some("detector".into());
    layer.label_family = Some("objects".into());
    let mut space = opk::ImageSpaceT::default();
    space.frame_id = 42;
    space.width = 640;
    space.height = 480;
    space.origin_x = 0.125;
    space.origin_y = 0.25;
    space.extent_width = 0.75;
    space.extent_height = 0.5;
    let mut bounding_box = opk::BoundingBoxT::default();
    bounding_box.x = 0.125;
    bounding_box.y = 0.25;
    bounding_box.width = 0.5;
    bounding_box.height = 0.75;
    bounding_box.space = Some(Box::new(space));
    let mut detection = opk::BoxDetectionT::default();
    detection.object = Some(Box::new(object));
    detection.box_ = Some(Box::new(bounding_box));
    detection.confidence = 0.875;
    detection.text = Some("car".into());
    let mut payload = opk::BoxDetectionsT::default();
    payload.layer = Some(Box::new(layer));
    payload.detections = Some(vec![detection]);

    let decoded = decode_boxes(payload);

    let layer = decoded.layer.unwrap();
    assert_eq!(layer.model.as_deref(), Some("detector"));
    assert_eq!(layer.label_family.as_deref(), Some("objects"));
    let detection = decoded.detections.unwrap().pop().unwrap();
    let object = detection.object.unwrap();
    assert_eq!(
        (object.id, object.parent_id, object.creation_timestamp_ns),
        (7, 3, 42)
    );
    assert_eq!(detection.confidence, 0.875);
    assert_eq!(detection.text.as_deref(), Some("car"));
    let bounding_box = detection.bounding_box.unwrap();
    assert_eq!(bounding_box.x, 0.125);
    assert_eq!(bounding_box.y, 0.25);
    assert_eq!(bounding_box.width, 0.5);
    assert_eq!(bounding_box.height, 0.75);
    let space = bounding_box.space.unwrap();
    assert_eq!((space.frame_id, space.width, space.height), (42, 640, 480));
    assert_eq!(space.origin_x, 0.125);
    assert_eq!(space.origin_y, 0.25);
    assert_eq!(space.extent_width, 0.75);
    assert_eq!(space.extent_height, 0.5);
}

#[test]
fn box_detection_mapping_preserves_optional_class_ids() {
    for class_id in [None, Some(0), Some(u32::MAX)] {
        let mut detection = opk::BoxDetectionT::default();
        detection.class_id = class_id;

        let mapped = BoxDetection::from(detection);

        assert_eq!(mapped.class_id, class_id);
    }
}

#[test]
fn box_detection_mapping_preserves_absent_geometry() {
    for has_box in [false, true] {
        let mut detection = opk::BoxDetectionT::default();
        detection.box_ = has_box.then(|| Box::new(opk::BoundingBoxT::default()));

        let mapped = BoxDetection::from(detection);

        let bounding_box = mapped.bounding_box;
        assert_eq!(bounding_box.is_some(), has_box);
        if let Some(bounding_box) = bounding_box {
            assert!(bounding_box.space.is_none());
        }
    }
}

#[test]
fn bounding_box_mapping_preserves_coordinate_units() {
    for (units, expected) in [
        (opk::CoordinateUnits::Pixels, CoordinateUnits::Pixels),
        (
            opk::CoordinateUnits::Normalized,
            CoordinateUnits::Normalized,
        ),
        (opk::CoordinateUnits(99), CoordinateUnits::Unknown(99)),
    ] {
        let mut bounding_box = opk::BoundingBoxT::default();
        bounding_box.units = units;

        let mapped = BoundingBox::from(bounding_box);

        assert_eq!(mapped.units, expected);
    }
}

#[test]
fn decode_keeps_box_order_across_skipped_payloads() {
    let mut second = opk::BoxDetectionsT::default();
    second.schema_minor = 1;
    let mut envelope = Envelope::new();
    envelope.add(opk::BoxDetectionsT::default());
    envelope.add(opk::ClassificationsT::default());
    envelope.add(second);

    let decoded = PerceptionResult::decode(&envelope.serialize()).unwrap();

    let [
        PerceptionPayload::BoxDetections(first),
        PerceptionPayload::BoxDetections(second),
    ] = decoded.entries()
    else {
        panic!("expected only the two box payloads");
    };
    assert_eq!((first.schema_minor, second.schema_minor), (0, 1));
}

#[test]
fn decode_rejects_unsupported_box_schema_major() {
    let mut payload = opk::BoxDetectionsT::default();
    payload.schema_major = 2;
    let mut envelope = Envelope::new();
    envelope.add(payload);
    let packet = envelope.serialize();

    let error = PerceptionResult::decode(&packet).unwrap_err();

    assert!(matches!(
        &error,
        PerceptionResultError::UnsupportedPayloadSchemaVersion {
            schema_major: 2,
            ..
        }
    ));
    assert_eq!(error.packet(), packet);
}

#[test]
fn decode_preserves_absent_and_empty_detections() {
    for detections in [None, Some(vec![])] {
        let has_detections = detections.is_some();
        let mut payload = opk::BoxDetectionsT::default();
        payload.detections = detections;

        let decoded = decode_boxes(payload);

        assert_eq!(decoded.detections.is_some(), has_detections);
        assert!(decoded.detections.as_ref().is_none_or(Vec::is_empty));
    }
}
