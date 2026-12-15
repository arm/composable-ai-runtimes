// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use media::device::{Device, DeviceType};
use pipewire as pw;

use super::{DeviceEventType, handle_global_added, handle_global_removed};

fn camera_global(
    node_id: u32,
    serial: &str,
    name: &str,
) -> pw::registry::GlobalObject<pw::properties::PropertiesBox> {
    pw::registry::GlobalObject {
        id: node_id,
        permissions: pw::permissions::PermissionFlags::all(),
        type_: pw::types::ObjectType::Node,
        version: 0,
        props: Some(pw::properties::properties! {
            *pw::keys::MEDIA_CLASS => "Video/Source",
            *pw::keys::OBJECT_SERIAL => serial,
            *pw::keys::NODE_NICK => name,
        }),
    }
}

#[test]
fn valid_camera_connection_updates_cache_and_publishes_connected() {
    let mut cache = HashMap::new();
    let mut events = Vec::new();

    handle_global_added(
        &camera_global(7, "42", "front-camera"),
        &mut cache,
        |event, device| {
            events.push((event, device.clone()));
        },
    );

    let expected = Device {
        node_id: 7,
        object_serial: 42,
        name: "front-camera".to_string(),
        device_type: DeviceType::Camera,
    };
    assert_eq!(cache.get(&7), Some(&expected));
    assert_eq!(events, vec![(DeviceEventType::Connected, expected)]);
}

#[test]
fn invalid_camera_metadata_changes_neither_cache_nor_events() {
    let existing = Device {
        node_id: 7,
        object_serial: 42,
        name: "front-camera".to_string(),
        device_type: DeviceType::Camera,
    };
    let mut cache = HashMap::from([(7, existing.clone())]);
    let mut events = Vec::new();

    handle_global_added(
        &camera_global(7, "invalid", "replacement-camera"),
        &mut cache,
        |event, device| {
            events.push((event, device.clone()));
        },
    );

    assert_eq!(cache, HashMap::from([(7, existing)]));
    assert!(events.is_empty());
}

#[test]
fn cached_camera_disconnection_removes_device_and_publishes_disconnected() {
    let camera = Device {
        node_id: 7,
        object_serial: 42,
        name: "front-camera".to_string(),
        device_type: DeviceType::Camera,
    };
    let mut cache = HashMap::from([(7, camera.clone())]);
    let mut events = Vec::new();

    handle_global_removed(7, &mut cache, |event, device| {
        events.push((event, device.clone()));
    });

    assert!(cache.is_empty());
    assert_eq!(events, vec![(DeviceEventType::Disconnected, camera)]);
}

#[test]
fn unknown_node_disconnection_changes_neither_cache_nor_events() {
    let camera = Device {
        node_id: 7,
        object_serial: 42,
        name: "front-camera".to_string(),
        device_type: DeviceType::Camera,
    };
    let mut cache = HashMap::from([(7, camera.clone())]);
    let mut events = Vec::new();

    handle_global_removed(8, &mut cache, |event, device| {
        events.push((event, device.clone()));
    });

    assert_eq!(cache, HashMap::from([(7, camera)]));
    assert!(events.is_empty());
}

#[test]
fn repeated_camera_global_replaces_cached_device_and_publishes_each_connection() {
    let mut cache = HashMap::new();
    let mut events = Vec::new();

    for global in [
        camera_global(7, "42", "front-camera"),
        camera_global(7, "43", "replacement-camera"),
    ] {
        handle_global_added(&global, &mut cache, |event, device| {
            events.push((event, device.clone()));
        });
    }

    assert_eq!(cache.len(), 1);
    assert_eq!(cache[&7].object_serial, 43);
    assert_eq!(cache[&7].name, "replacement-camera");
    assert_eq!(events.len(), 2);
    assert!(
        events
            .iter()
            .all(|(event, _)| *event == DeviceEventType::Connected)
    );
    assert_eq!(events[0].1.object_serial, 42);
    assert_eq!(events[1].1.object_serial, 43);
}
