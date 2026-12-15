// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use super::parameters::{
    DeviceStreamFormat, FrameRate, Resolution, StreamFormat, StreamFormatFilter,
};
use super::snapshot::SnapshotError;
use super::{
    server::serving_health_service,
    service::{
        MediaApiService, MediaServiceProvider, media,
        media::media_service_client::MediaServiceClient,
        media::media_service_server::MediaServiceServer,
    },
};
use crate::device::{Device, DeviceType};
use media::device_stream_configuration::Format;
use media::device_stream_configuration_request::Filter;
use tokio::{net::TcpListener, sync::oneshot, task::JoinHandle};
use tokio_stream::wrappers::TcpListenerStream;
use tonic::{Code, transport::Channel, transport::Server};
use tonic_health::pb::HealthCheckRequest;
use tonic_health::pb::health_check_response;
use tonic_health::pb::health_client::HealthClient;

const TEST_CAMERA_ID: u64 = 101;
const TEST_CAMERA_TARGET: u64 = 52;

struct RunningServer {
    client: MediaServiceClient<Channel>,
    health_client: HealthClient<Channel>,
    shutdown: oneshot::Sender<()>,
    task: JoinHandle<Result<(), tonic::transport::Error>>,
}

impl RunningServer {
    async fn shutdown(self) {
        let _ = self.shutdown.send(());

        self.task
            .await
            .expect("server task should not panic")
            .expect("server should shut down cleanly");
    }
}

fn listed_devices(device_type: Option<DeviceType>) -> Result<Vec<Device>, SnapshotError> {
    assert_eq!(device_type, Some(DeviceType::Camera));
    Ok(vec![
        Device {
            node_id: 7,
            object_serial: TEST_CAMERA_ID,
            name: "front-door".to_string(),
            device_type: DeviceType::Camera,
        },
        Device {
            node_id: 8,
            object_serial: 202,
            name: "loading-bay".to_string(),
            device_type: DeviceType::Camera,
        },
    ])
}

fn camera_formats(
    device_id: u64,
    _filter: Option<StreamFormatFilter>,
) -> Result<(u64, Vec<DeviceStreamFormat>), SnapshotError> {
    assert_eq!(device_id, TEST_CAMERA_ID);
    Ok((
        TEST_CAMERA_TARGET,
        vec![DeviceStreamFormat::Video(StreamFormat {
            resolution: Resolution {
                width: 1920,
                height: 1080,
            },
            pixel_format: "RGB".to_string(),
            frame_rate: FrameRate {
                numerator: 30,
                denominator: 1,
            },
        })],
    ))
}

fn requested_camera_formats(
    device_id: u64,
    filter: Option<StreamFormatFilter>,
) -> Result<(u64, Vec<DeviceStreamFormat>), SnapshotError> {
    assert_eq!(device_id, TEST_CAMERA_ID);
    let filter = filter.expect("provider should receive the requested format filter");
    let resolution = filter
        .resolution
        .expect("provider should receive the requested resolution");
    let frame_rate = filter
        .frame_rate
        .expect("provider should receive the requested frame rate");
    Ok((
        TEST_CAMERA_TARGET,
        vec![DeviceStreamFormat::Video(StreamFormat {
            resolution: Resolution {
                width: resolution.width,
                height: resolution.height,
            },
            pixel_format: filter.pixel_format,
            frame_rate: FrameRate {
                numerator: frame_rate.numerator,
                denominator: frame_rate.denominator,
            },
        })],
    ))
}

fn no_camera_formats(
    _device_id: u64,
    _filter: Option<StreamFormatFilter>,
) -> Result<(u64, Vec<DeviceStreamFormat>), SnapshotError> {
    Ok((TEST_CAMERA_TARGET, Vec::new()))
}

fn missing_camera_formats(
    device_id: u64,
    _filter: Option<StreamFormatFilter>,
) -> Result<(u64, Vec<DeviceStreamFormat>), SnapshotError> {
    Err(SnapshotError::NotFound(device_id))
}

fn unavailable_camera_formats(
    _device_id: u64,
    _filter: Option<StreamFormatFilter>,
) -> Result<(u64, Vec<DeviceStreamFormat>), SnapshotError> {
    Err(SnapshotError::Unavailable(
        "fake provider unavailable".to_string(),
    ))
}

fn unavailable_devices(_device_type: Option<DeviceType>) -> Result<Vec<Device>, SnapshotError> {
    Err(SnapshotError::Unavailable(
        "fake provider unavailable".to_string(),
    ))
}

async fn start_server(provider: MediaServiceProvider) -> RunningServer {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test server should bind to a local ephemeral port");
    let addr = listener
        .local_addr()
        .expect("test server should have a local address");
    let (shutdown, shutdown_rx) = oneshot::channel();

    let (_health_reporter, health_service) = serving_health_service().await;
    let service = MediaServiceServer::new(MediaApiService { provider });
    let task = tokio::spawn(async move {
        Server::builder()
            .add_service(service)
            .add_service(health_service)
            .serve_with_incoming_shutdown(TcpListenerStream::new(listener), async {
                let _ = shutdown_rx.await;
            })
            .await
    });

    let client = MediaServiceClient::connect(format!("http://{addr}"))
        .await
        .expect("client should connect to the test server");
    let health_channel = Channel::from_shared(format!("http://{addr}"))
        .expect("health endpoint should be valid")
        .connect()
        .await
        .expect("health client should connect to the test server");
    let health_client = HealthClient::new(health_channel);

    RunningServer {
        client,
        health_client,
        shutdown,
        task,
    }
}

#[tokio::test]
async fn list_devices_requests_camera_device_type() {
    let mut server = start_server(MediaServiceProvider {
        list_devices: |device_type| {
            assert_eq!(device_type, Some(DeviceType::Camera));
            Ok(Vec::new())
        },
        ..Default::default()
    })
    .await;

    let response = server
        .client
        .list_devices(media::ListDevicesRequest {
            device_type: Some(media::DeviceType::Camera.into()),
        })
        .await;

    server.shutdown().await;

    let response = response.expect("list_devices should succeed");
    assert!(response.into_inner().devices.is_empty());
}

#[tokio::test]
async fn list_devices_returns_provider_camera_identities() {
    let mut server = start_server(MediaServiceProvider {
        list_devices: listed_devices,
        ..Default::default()
    })
    .await;

    let response = server
        .client
        .list_devices(media::ListDevicesRequest {
            device_type: Some(media::DeviceType::Camera.into()),
        })
        .await;

    server.shutdown().await;

    let response = response.expect("list_devices should succeed");

    let identities = response
        .into_inner()
        .devices
        .into_iter()
        .map(|device| (device.id, device.name, device.device_type))
        .collect::<Vec<_>>();

    assert_eq!(
        identities,
        vec![
            (
                TEST_CAMERA_ID,
                "front-door".to_string(),
                media::DeviceType::Camera.into(),
            ),
            (
                202,
                "loading-bay".to_string(),
                media::DeviceType::Camera.into(),
            )
        ]
    );
}

#[tokio::test]
async fn list_devices_maps_provider_failure_to_unavailable() {
    let mut server = start_server(MediaServiceProvider {
        list_devices: unavailable_devices,
        ..Default::default()
    })
    .await;

    let err = server
        .client
        .list_devices(media::ListDevicesRequest {
            device_type: Some(media::DeviceType::Camera.into()),
        })
        .await;

    server.shutdown().await;

    let err = err.expect_err("list_devices should fail");

    assert_eq!(err.code(), Code::Unavailable);
    assert_eq!(err.message(), "fake provider unavailable");
}

#[tokio::test]
async fn health_check_reports_serving() {
    let mut server = start_server(MediaServiceProvider {
        list_devices: unavailable_devices,
        ..Default::default()
    })
    .await;

    let response = server
        .health_client
        .check(HealthCheckRequest::default())
        .await
        .expect("health check should succeed")
        .into_inner();

    server.shutdown().await;

    assert_eq!(
        health_check_response::ServingStatus::try_from(response.status)
            .expect("health status should be known"),
        health_check_response::ServingStatus::Serving
    );
}

#[tokio::test]
async fn get_device_stream_configurations_returns_provider_formats() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: camera_formats,
        ..Default::default()
    })
    .await;

    let response = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: TEST_CAMERA_ID,
            filter: None,
        })
        .await;

    server.shutdown().await;

    let configurations = response
        .expect("get_device_stream_configurations should succeed")
        .into_inner()
        .configurations;

    let expected = vec![media::DeviceStreamConfiguration {
        target: TEST_CAMERA_TARGET.to_string(),
        device_id: TEST_CAMERA_ID,
        format: Some(Format::VideoFormat(media::StreamFormat {
            resolution: Some(media::Resolution {
                width: 1920,
                height: 1080,
            }),
            pixel_format: "RGB".to_string(),
            frame_rate: Some(media::FrameRate {
                numerator: 30,
                denominator: 1,
            }),
        })),
    }];

    assert_eq!(configurations, expected);
}

#[tokio::test]
async fn get_device_stream_configurations_passes_filter_to_provider() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: requested_camera_formats,
        ..Default::default()
    })
    .await;
    let requested_format = media::StreamFormat {
        resolution: Some(media::Resolution {
            width: 1280,
            height: 720,
        }),
        pixel_format: "YUY2".to_string(),
        frame_rate: Some(media::FrameRate {
            numerator: 45,
            denominator: 1,
        }),
    };

    let response = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: TEST_CAMERA_ID,
            filter: Some(Filter::VideoFormat(requested_format.clone())),
        })
        .await;

    server.shutdown().await;

    let configurations = response
        .expect("get_device_stream_configurations should succeed")
        .into_inner()
        .configurations;
    assert_eq!(
        configurations,
        vec![media::DeviceStreamConfiguration {
            target: TEST_CAMERA_TARGET.to_string(),
            device_id: TEST_CAMERA_ID,
            format: Some(Format::VideoFormat(requested_format)),
        }]
    );
}

#[tokio::test]
async fn get_device_stream_configurations_returns_empty_response() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: no_camera_formats,
        ..Default::default()
    })
    .await;

    let response = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: TEST_CAMERA_ID,
            filter: None,
        })
        .await;

    server.shutdown().await;

    let configurations = response
        .expect("get_device_stream_configurations should succeed")
        .into_inner()
        .configurations;

    assert!(configurations.is_empty());
}

#[tokio::test]
async fn get_device_stream_configurations_maps_not_found() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: missing_camera_formats,
        ..Default::default()
    })
    .await;

    let err = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: TEST_CAMERA_ID,
            filter: None,
        })
        .await;

    server.shutdown().await;

    let err = err.expect_err("get_device_stream_configurations should fail");

    assert_eq!(err.code(), Code::NotFound);
    assert_eq!(
        err.message(),
        format!("device {TEST_CAMERA_ID} was not found")
    );
}

#[tokio::test]
async fn get_device_stream_configurations_rejects_invalid_request() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: |_, _| panic!("invalid requests must not query the provider"),
        ..Default::default()
    })
    .await;

    let err = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: 0,
            filter: None,
        })
        .await;

    server.shutdown().await;

    let err = err.expect_err("get_device_stream_configurations should fail");

    assert_eq!(err.code(), Code::InvalidArgument);
    assert_eq!(err.message(), "device_id must be greater than zero");
}

#[tokio::test]
async fn get_device_stream_configurations_maps_provider_failure_to_unavailable() {
    let mut server = start_server(MediaServiceProvider {
        list_device_stream_formats: unavailable_camera_formats,
        ..Default::default()
    })
    .await;

    let err = server
        .client
        .get_device_stream_configurations(media::DeviceStreamConfigurationRequest {
            device_id: TEST_CAMERA_ID,
            filter: None,
        })
        .await;

    server.shutdown().await;

    let err = err.expect_err("get_device_stream_configurations should fail");

    assert_eq!(err.code(), Code::Unavailable);
    assert_eq!(err.message(), "fake provider unavailable");
}
