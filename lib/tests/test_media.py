# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Integration tests for the Python media-service API."""

import asyncio
import inspect
import multiprocessing
from collections.abc import Callable, Generator
from concurrent.futures import ThreadPoolExecutor
from multiprocessing.queues import Queue
from multiprocessing.synchronize import Event
from typing import Any, TypedDict

import cairn
import grpc
import pytest
from cairn import (
    AudioFormat,
    Camera,
    Device,
    DeviceStreamConfiguration,
    DeviceStreamFormat,
    DeviceStreamFormatFilter,
    DeviceType,
    FrameRate,
    Media,
    Resolution,
    StreamConfiguration,
    StreamFormat,
    StreamFormatFilter,
)
from generated import media_service_pb2 as camera_proto
from grpc_health.v1 import health_pb2


class DeviceSelectionArguments(TypedDict, total=False):
    device_type: DeviceType | None
    device_id: int | None


class MockMediaService:
    def __init__(
        self, response_kind: str, requests: Any,
        discovery_gate: tuple[Event, Event] | None = None,
    ) -> None:
        self.response_kind = response_kind
        self.requests = requests
        self.discovery_gate = discovery_gate

    def wait_for_discovery(self, context: grpc.ServicerContext) -> None:
        if self.discovery_gate is not None:
            started, release = self.discovery_gate
            started.set()
            if not release.wait(timeout=10):
                context.abort(
                    grpc.StatusCode.DEADLINE_EXCEEDED,
                    "Python did not release the pending discovery RPC",
                )
            if self.response_kind == "unavailable":
                context.abort(grpc.StatusCode.UNAVAILABLE, "PipeWire unavailable")

    def list_devices(
        self, request: camera_proto.ListDevicesRequest, context: grpc.ServicerContext
    ) -> camera_proto.ListDevicesResponse:
        self.requests.put(request.SerializeToString())
        self.wait_for_discovery(context)
        if self.response_kind == "unavailable-devices":
            context.abort(grpc.StatusCode.UNAVAILABLE, "PipeWire unavailable")
        if self.response_kind == "unimplemented-devices":
            context.abort(grpc.StatusCode.UNIMPLEMENTED, "device discovery unavailable")
        devices = [
            camera_proto.Device(id=7, name="front", device_type=0),
            camera_proto.Device(id=8, name="microphone", device_type=1),
            camera_proto.Device(id=9, name="speaker", device_type=2),
        ]
        if self.response_kind == "no-devices":
            devices = []
        elif self.response_kind == "only-cameras":
            devices = devices[:1]
        if request.HasField("device_type"):
            devices = [d for d in devices if d.device_type == request.device_type]
        return camera_proto.ListDevicesResponse(devices=devices)

    def list_cameras(
        self, _request: camera_proto.ListRequest, context: grpc.ServicerContext
    ) -> camera_proto.ListCamerasResponse:
        self.wait_for_discovery(context)
        cameras = [camera_proto.Camera(id=7, name="front")]
        if self.response_kind == "unavailable-cameras":
            context.abort(grpc.StatusCode.UNAVAILABLE, "PipeWire unavailable")
        elif self.response_kind == "no-cameras":
            cameras = []
        return camera_proto.ListCamerasResponse(cameras=cameras)

    def get_stream_configurations(
        self,
        request: camera_proto.StreamConfigurationRequest,
        context: grpc.ServicerContext,
    ) -> camera_proto.StreamConfigurationResponse:
        self.requests.put(request.SerializeToString())
        self.wait_for_discovery(context)
        if self.response_kind == "empty":
            return camera_proto.StreamConfigurationResponse()
        if self.response_kind == "missing-format":
            return camera_proto.StreamConfigurationResponse(
                configurations=[
                    camera_proto.StreamConfiguration(target="52", camera_id=7)
                ]
            )
        return camera_proto.StreamConfigurationResponse(
            configurations=[
                camera_proto.StreamConfiguration(
                    target="52",
                    camera_id=7,
                    format=camera_proto.StreamFormat(
                        resolution=camera_proto.Resolution(width=1920, height=1080),
                        pixel_format="RGB",
                        frame_rate=camera_proto.FrameRate(numerator=30, denominator=1),
                    ),
                )
            ]
        )

    def get_device_stream_configurations(
        self, request: camera_proto.DeviceStreamConfigurationRequest,
        context: grpc.ServicerContext,
    ) -> camera_proto.DeviceStreamConfigurationResponse:
        self.requests.put(request.SerializeToString())
        self.wait_for_discovery(context)
        if self.response_kind == "unavailable":
            context.abort(grpc.StatusCode.UNAVAILABLE, "PipeWire unavailable")
        if self.response_kind == "empty":
            return camera_proto.DeviceStreamConfigurationResponse()
        configuration = camera_proto.DeviceStreamConfiguration(
            target="opaque:52", device_id=request.device_id,
        )
        if self.response_kind != "missing-format":
            if request.device_id == 7:
                configuration.video_format.CopyFrom(camera_proto.StreamFormat(
                    resolution=camera_proto.Resolution(width=1920, height=1080),
                    pixel_format="RGB",
                    frame_rate=camera_proto.FrameRate(numerator=30000, denominator=1001),
                ))
            else:
                configuration.audio_format.CopyFrom(camera_proto.AudioFormat(
                    sample_rate=48000, channels=2, sample_format="F32LE",
                    channel_layout=["FL", "FR"], interleaved=request.device_id == 8,
                ))
        return camera_proto.DeviceStreamConfigurationResponse(configurations=[configuration])


def run_mock_media_service(
    response_kind: str, ready: Any, requests: Any, stop: Any,
    discovery_gate: tuple[Event, Event] | None = None,
) -> None:
    service = MockMediaService(response_kind, requests, discovery_gate)
    executor = ThreadPoolExecutor(max_workers=2)
    server = grpc.server(executor)
    server.add_generic_rpc_handlers(
        (
            grpc.method_handlers_generic_handler(
                "cairn.media.v1.MediaService",
                {
                    "GetDeviceStreamConfigurations": grpc.unary_unary_rpc_method_handler(
                        service.get_device_stream_configurations,
                        request_deserializer=camera_proto.DeviceStreamConfigurationRequest.FromString,
                        response_serializer=camera_proto.DeviceStreamConfigurationResponse.SerializeToString,
                    ),
                    "ListDevices": grpc.unary_unary_rpc_method_handler(
                        service.list_devices,
                        request_deserializer=camera_proto.ListDevicesRequest.FromString,
                        response_serializer=camera_proto.ListDevicesResponse.SerializeToString,
                    ),
                    "ListCameras": grpc.unary_unary_rpc_method_handler(
                        service.list_cameras,
                        request_deserializer=camera_proto.ListRequest.FromString,
                        response_serializer=camera_proto.ListCamerasResponse.SerializeToString,
                    ),
                    "get_stream_configurations": grpc.unary_unary_rpc_method_handler(
                        service.get_stream_configurations,
                        request_deserializer=camera_proto.StreamConfigurationRequest.FromString,
                        response_serializer=camera_proto.StreamConfigurationResponse.SerializeToString,
                    ),
                },
            ),
        )
    )
    health_response = health_pb2.HealthCheckResponse(
        status=health_pb2.HealthCheckResponse.SERVING
    )
    server.add_generic_rpc_handlers(
        (
            grpc.method_handlers_generic_handler(
                "grpc.health.v1.Health",
                {
                    "Watch": grpc.unary_stream_rpc_method_handler(
                        lambda _request, _context: iter([health_response]),
                        response_serializer=health_pb2.HealthCheckResponse.SerializeToString,
                    )
                },
            ),
        )
    )
    port = server.add_insecure_port("127.0.0.1:0")
    server.start()
    ready.put(port)
    stop.wait()
    server.stop(0).wait()
    executor.shutdown(wait=True)


@pytest.fixture
def discovery_gate() -> Generator[tuple[Event, Event]]:
    context = multiprocessing.get_context("spawn")
    started, release = context.Event(), context.Event()
    try:
        yield started, release
    finally:
        release.set()


def mock_media_service(
    response_kind: str, discovery_gate: tuple[Event, Event] | None = None,
) -> Generator[tuple[str, "Queue[bytes]"]]:
    context = multiprocessing.get_context("spawn")
    ready = context.Queue()
    requests = context.Queue()
    stop = context.Event()
    process = context.Process(
        target=run_mock_media_service,
        args=(response_kind, ready, requests, stop, discovery_gate),
    )
    process.start()

    try:
        port = ready.get(timeout=10)
        yield f"http://127.0.0.1:{port}", requests
    finally:
        if discovery_gate is not None:
            discovery_gate[1].set()
        stop.set()
        process.join(timeout=10)
        if process.is_alive():
            process.kill()
            process.join()


@pytest.fixture
def media_service(
    request: pytest.FixtureRequest,
) -> Generator[tuple[str, "Queue[bytes]"]]:
    yield from mock_media_service(getattr(request, "param", "valid"))


@pytest.fixture
def gated_media_service(
    request: pytest.FixtureRequest, discovery_gate: tuple[Event, Event],
) -> Generator[tuple[str, "Queue[bytes]"]]:
    yield from mock_media_service(getattr(request, "param", "valid"), discovery_gate)


@pytest.fixture
def empty_media_service() -> Generator[tuple[str, "Queue[bytes]"]]:
    yield from mock_media_service("empty")


@pytest.fixture
def unavailable_media_service() -> Generator[tuple[str, "Queue[bytes]"]]:
    yield from mock_media_service("unavailable-devices")


async def camera_from_service(endpoint: str) -> Camera:
    service = await Media.connect(endpoint)
    cameras = service.list_cameras()

    assert len(cameras) == 1
    assert not hasattr(cameras[0], "supported_formats")
    return cameras[0]


def test_list_devices_maps_metadata(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> None:
        client = await Media.connect(media_service[0])
        devices = client.list_devices()
        assert all(isinstance(device, Device) for device in devices)
        assert [(d.id, d.name, d.device_type) for d in devices] == [
            (7, "front", DeviceType.Camera),
            (8, "microphone", DeviceType.Microphone),
            (9, "speaker", DeviceType.Speaker),
        ]

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize("device_type, expected_id", [
    (DeviceType.Camera, 7),
    (DeviceType.Microphone, 8),
    (DeviceType.Speaker, 9),
])
def test_list_devices_forwards_type_filter(
    media_service: tuple[str, "Queue[bytes]"],
    device_type: DeviceType, expected_id: int,
) -> None:
    async def discover() -> None:
        client = await Media.connect(media_service[0])
        devices = client.list_devices(device_type=device_type)
        assert [(d.id, d.device_type) for d in devices] == [(expected_id, device_type)]

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


def test_device_types_support_sets_and_dictionary_keys(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> list[Device]:
        client = await Media.connect(media_service[0])
        return client.list_devices()

    devices = asyncio.run(asyncio.wait_for(discover(), timeout=5))
    assert {d.device_type for d in devices} == {
        DeviceType.Camera, DeviceType.Microphone, DeviceType.Speaker,
    }
    assert {d.device_type: d.id for d in devices} == {
        DeviceType.Camera: 7,
        DeviceType.Microphone: 8,
        DeviceType.Speaker: 9,
    }


@pytest.mark.parametrize(
    "device_type, device_id, expected_request",
    [
        (None, 8, camera_proto.ListDevicesRequest()),
        (DeviceType.Microphone, None, camera_proto.ListDevicesRequest(device_type=1)),
    ],
)
def test_get_device_selects_by_id_and_type(
    media_service: tuple[str, "Queue[bytes]"],
    device_type: DeviceType | None,
    device_id: int | None,
    expected_request: camera_proto.ListDevicesRequest,
) -> None:
    endpoint, requests = media_service

    async def discover() -> None:
        service = await Media.connect(endpoint)
        device = await service.get_device(device_type=device_type, device_id=device_id)
        assert isinstance(device, Device)
        assert (device.id, device.name, device.device_type) == (
            8, "microphone", DeviceType.Microphone
        )

    asyncio.run(asyncio.wait_for(discover(), timeout=5))
    request = camera_proto.ListDevicesRequest.FromString(requests.get(timeout=1))
    assert request == expected_request


@pytest.mark.parametrize("media_service", ["no-devices", "only-cameras"], indirect=True)
def test_device_discovery_handles_no_matching_devices(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        assert service.list_devices(DeviceType.Microphone) == []
        assert await service.get_device(device_type=DeviceType.Microphone) is None
        with pytest.raises(LookupError, match="device 123 was not found"):
            await service.get_device(device_id=123)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize(
    "media_service, message",
    [
        ("unavailable-devices", "PipeWire unavailable"),
        ("unimplemented-devices", "device discovery unavailable"),
    ],
    indirect=["media_service"],
)
def test_device_discovery_propagates_rpc_errors(
    media_service: tuple[str, "Queue[bytes]"], message: str,
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        with pytest.raises(RuntimeError, match=message):
            service.list_devices(DeviceType.Microphone)
        for device_type, device_id in [
            (None, 8),
            (DeviceType.Microphone, None),
        ]:
            with pytest.raises(RuntimeError, match=message):
                await service.get_device(device_type=device_type, device_id=device_id)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize("arguments", [
    pytest.param({}, id="omitted"),
    pytest.param({"device_type": None, "device_id": None}, id="both-none"),
    pytest.param({"device_type": DeviceType.Microphone, "device_id": 8}, id="both-matching"),
    pytest.param({"device_type": DeviceType.Camera, "device_id": 8}, id="both-mismatched"),
])
def test_get_device_requires_exactly_one_filter(
    unavailable_media_service: tuple[str, "Queue[bytes]"],
    arguments: DeviceSelectionArguments,
) -> None:
    async def discover() -> None:
        service = await Media.connect(unavailable_media_service[0])
        with pytest.raises(TypeError, match="requires exactly one"):
            await service.get_device(**arguments)  # type: ignore[call-overload]

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


def test_device_types_are_exported_from_package() -> None:
    for name in [
        "Device", "DeviceType", "AudioFormat",
        "DeviceStreamConfiguration", "DeviceStreamFormat", "DeviceStreamFormatFilter",
    ]:
        assert name in cairn.__all__
        assert getattr(cairn, name) is getattr(cairn.media, name)


@pytest.mark.parametrize("device_id, format_type", [
    (7, DeviceStreamFormat.Video), (8, DeviceStreamFormat.Audio),
])
def test_device_configuration_discovery(
    media_service: tuple[str, "Queue[bytes]"], device_id: int,
    format_type: type[DeviceStreamFormat],
) -> None:
    async def discover() -> list[DeviceStreamConfiguration]:
        client = await Media.connect(media_service[0])
        device = await client.get_device(device_id=device_id)
        del client
        return await device.get_stream_configurations()

    configurations = asyncio.run(asyncio.wait_for(discover(), timeout=5))
    assert len(configurations) == 1
    configuration = configurations[0]
    assert (configuration.target, configuration.device_id) == ("opaque:52", device_id)
    assert isinstance(configuration.format, format_type)


@pytest.mark.parametrize("device_id, format_type", [
    (7, DeviceStreamFormat.Video), (8, DeviceStreamFormat.Audio),
])
def test_media_device_configuration_discovery(
    media_service: tuple[str, "Queue[bytes]"], device_id: int,
    format_type: type[DeviceStreamFormat],
) -> None:
    async def discover() -> list[DeviceStreamConfiguration]:
        client = await Media.connect(media_service[0])
        return client.get_device_stream_configurations(device_id)

    configurations = asyncio.run(asyncio.wait_for(discover(), timeout=5))
    assert len(configurations) == 1
    configuration = configurations[0]
    assert (configuration.target, configuration.device_id) == ("opaque:52", device_id)
    assert isinstance(configuration.format, format_type)


def discover_with_python_progress[T](
    endpoint: str, discovery_gate: tuple[Event, Event],
    call: Callable[[Media], T],
) -> T:
    started, release = discovery_gate

    async def discover() -> T:
        client = await Media.connect(endpoint)
        pending = asyncio.create_task(asyncio.to_thread(call, client))
        try:
            # Only Python on the event loop can release the backend's pending RPC.
            while not started.is_set() and not pending.done():
                await asyncio.sleep(0.01)
            assert started.is_set(), "discovery did not reach the backend"
            release.set()
            return await pending
        finally:
            release.set()
            await asyncio.gather(pending, return_exceptions=True)

    return asyncio.run(asyncio.wait_for(discover(), timeout=20))


def test_list_cameras_allows_python_progress(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
) -> None:
    cameras = discover_with_python_progress(
        gated_media_service[0], discovery_gate, Media.list_cameras,
    )
    assert [camera.id for camera in cameras] == [7]


def test_list_devices_allows_python_progress(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
) -> None:
    devices = discover_with_python_progress(
        gated_media_service[0], discovery_gate,
        lambda client: client.list_devices(DeviceType.Camera),
    )
    assert [device.id for device in devices] == [7]


def test_get_stream_configurations_allows_python_progress(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
) -> None:
    filter = StreamFormatFilter(pixel_format="RGB")
    configurations = discover_with_python_progress(
        gated_media_service[0], discovery_gate,
        lambda client: client.get_stream_configurations(7, filter),
    )
    assert len(configurations) == 1


def test_get_device_stream_configurations_allows_python_progress(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
) -> None:
    filter = DeviceStreamFormatFilter.Video(StreamFormatFilter(pixel_format="RGB"))
    configurations = discover_with_python_progress(
        gated_media_service[0], discovery_gate,
        lambda client: client.get_device_stream_configurations(7, filter),
    )
    assert len(configurations) == 1


@pytest.mark.parametrize("gated_media_service", ["unavailable"], indirect=True)
@pytest.mark.parametrize("call", [
    pytest.param(Media.list_cameras, id="list_cameras"),
    pytest.param(Media.list_devices, id="list_devices"),
    pytest.param(
        lambda client: client.get_stream_configurations(7),
        id="get_stream_configurations",
    ),
    pytest.param(
        lambda client: client.get_device_stream_configurations(7),
        id="get_device_stream_configurations",
    ),
])
def test_synchronous_discovery_allows_python_progress_on_backend_error(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
    call: Callable[[Media], object],
) -> None:
    with pytest.raises(RuntimeError, match="PipeWire unavailable"):
        discover_with_python_progress(gated_media_service[0], discovery_gate, call)


@pytest.mark.parametrize("first_call, first_request", [
    pytest.param(Media.list_cameras, None, id="list_cameras"),
    pytest.param(
        lambda client: client.get_stream_configurations(7),
        camera_proto.StreamConfigurationRequest(camera_id=7).SerializeToString(),
        id="get_stream_configurations",
    ),
])
def test_synchronous_discovery_shares_media_client(
    gated_media_service: tuple[str, "Queue[bytes]"],
    discovery_gate: tuple[Event, Event],
    first_call: Callable[[Media], list[Camera] | list[StreamConfiguration]],
    first_request: bytes | None,
) -> None:
    endpoint, requests = gated_media_service
    started, release = discovery_gate

    async def discover() -> None:
        client = await Media.connect(endpoint)
        first = asyncio.create_task(asyncio.to_thread(first_call, client))
        pending: list[asyncio.Task[object]] = [first]
        try:
            while not started.is_set() and not first.done():
                await asyncio.sleep(0.01)
            assert started.is_set(), "first discovery did not reach the backend"
            if first_request is not None:
                assert requests.get(timeout=1) == first_request

            devices = asyncio.create_task(asyncio.to_thread(client.list_devices))
            pending.append(devices)
            # The second RPC must reach the backend while the first is still gated.
            request = asyncio.create_task(asyncio.to_thread(requests.get, timeout=5))
            pending.append(request)
            done, _ = await asyncio.wait([devices, request], return_when=asyncio.FIRST_COMPLETED)
            if devices in done:
                await devices  # Surface borrow errors instead of a queue timeout.
            assert await request == camera_proto.ListDevicesRequest().SerializeToString()
            assert not first.done()

            release.set()
            first_result, device_result = await asyncio.gather(first, devices)
            assert len(first_result) == 1
            assert [device.id for device in device_result] == [7, 8, 9]
        finally:
            release.set()
            await asyncio.gather(*pending, return_exceptions=True)

    asyncio.run(asyncio.wait_for(discover(), timeout=20))


def test_device_configurations_forward_video_filter(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    endpoint, requests = media_service
    filter = DeviceStreamFormatFilter.Video(StreamFormatFilter(
        resolution=Resolution(1920, 1080), pixel_format="RGB",
        frame_rate=FrameRate(30000, 1001),
    ))

    async def discover() -> None:
        client = await Media.connect(endpoint)
        device = await client.get_device(device_id=7)
        requests.get(timeout=1)  # Consume the discovery request.
        await device.get_stream_configurations(filter)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))
    request = camera_proto.DeviceStreamConfigurationRequest.FromString(requests.get(timeout=1))
    assert request == camera_proto.DeviceStreamConfigurationRequest(
        device_id=7,
        video_format=camera_proto.StreamFormat(
            resolution=camera_proto.Resolution(width=1920, height=1080), pixel_format="RGB",
            frame_rate=camera_proto.FrameRate(numerator=30000, denominator=1001),
        ),
    )


def test_media_device_configurations_forward_video_filter(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    endpoint, requests = media_service
    filter = DeviceStreamFormatFilter.Video(StreamFormatFilter(
        resolution=Resolution(1920, 1080), pixel_format="RGB",
        frame_rate=FrameRate(30000, 1001),
    ))

    async def discover() -> None:
        client = await Media.connect(endpoint)
        client.get_device_stream_configurations(7, filter)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))
    request = camera_proto.DeviceStreamConfigurationRequest.FromString(requests.get(timeout=1))
    assert request == camera_proto.DeviceStreamConfigurationRequest(
        device_id=7,
        video_format=camera_proto.StreamFormat(
            resolution=camera_proto.Resolution(width=1920, height=1080), pixel_format="RGB",
            frame_rate=camera_proto.FrameRate(numerator=30000, denominator=1001),
        ),
    )


def test_video_device_configuration_constructor_preserves_fields() -> None:
    format = DeviceStreamFormat.Video(StreamFormat(
        Resolution(1920, 1080), "RGB", FrameRate(30000, 1001),
    ))
    configuration = DeviceStreamConfiguration("opaque:52", 7, format)

    assert (configuration.target, configuration.device_id) == ("opaque:52", 7)
    actual_format = configuration.format
    assert isinstance(actual_format, DeviceStreamFormat.Video)
    video = actual_format[0]
    assert (video.resolution.width, video.resolution.height, video.pixel_format) == (1920, 1080, "RGB")
    assert (video.frame_rate.numerator, video.frame_rate.denominator) == (30000, 1001)


@pytest.mark.parametrize("interleaved", [False, True])
def test_audio_device_configuration_constructor_preserves_fields(interleaved: bool) -> None:
    format = DeviceStreamFormat.Audio(
        AudioFormat(48000, 2, "F32LE", ["FL", "FR"], interleaved),
    )
    configuration = DeviceStreamConfiguration("opaque:52", 8, format)

    assert (configuration.target, configuration.device_id) == ("opaque:52", 8)
    actual_format = configuration.format
    assert isinstance(actual_format, DeviceStreamFormat.Audio)
    audio = actual_format[0]
    assert (audio.sample_rate, audio.channels, audio.sample_format) == (48000, 2, "F32LE")
    assert audio.channel_layout == ["FL", "FR"]
    assert audio.interleaved == interleaved


def test_device_configurations_handle_empty_responses(
    empty_media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> None:
        service = await Media.connect(empty_media_service[0])
        device = await service.get_device(device_id=7)
        assert await device.get_stream_configurations() == []

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


def test_media_device_configurations_handle_empty_responses(
    empty_media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> None:
        service = await Media.connect(empty_media_service[0])
        assert service.get_device_stream_configurations(7) == []

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize("media_service, message", [
    ("missing-format", "missing its format"),
    ("unavailable", "PipeWire unavailable"),
], indirect=["media_service"])
def test_device_configurations_propagate_errors(
    media_service: tuple[str, "Queue[bytes]"], message: str,
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        device = await service.get_device(device_id=7)
        with pytest.raises(RuntimeError, match=message):
            await device.get_stream_configurations()

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize("media_service, message", [
    ("missing-format", "missing its format"),
    ("unavailable", "PipeWire unavailable"),
], indirect=["media_service"])
def test_media_device_configurations_propagate_errors(
    media_service: tuple[str, "Queue[bytes]"], message: str,
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        with pytest.raises(RuntimeError, match=message):
            service.get_device_stream_configurations(7)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize("camera_id", [None, 7])
def test_get_camera_returns_camera_with_configuration_discovery(
    media_service: tuple[str, "Queue[bytes]"],
    camera_id: int | None,
) -> None:
    endpoint, requests = media_service

    async def discover() -> None:
        service = await Media.connect(endpoint)
        camera = await service.get_camera(camera_id=camera_id)
        assert isinstance(camera, Camera)
        assert (camera.id, camera.name) == (7, "front")
        configurations = await camera.get_stream_configurations()
        assert configurations[0].camera_id == 7

    asyncio.run(asyncio.wait_for(discover(), timeout=5))
    request = camera_proto.StreamConfigurationRequest.FromString(requests.get(timeout=1))
    assert request.camera_id == 7


@pytest.mark.parametrize("media_service", ["no-cameras"], indirect=True)
def test_get_camera_returns_none_when_no_cameras_are_available(
    media_service: tuple[str, "Queue[bytes]"],
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        assert await service.get_camera() is None
        assert await service.get_camera(camera_id=None) is None

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


@pytest.mark.parametrize(
    "media_service, camera_id, error_type, message",
    [
        ("valid", 123, LookupError, "device 123 was not found"),
        ("no-cameras", 123, LookupError, "device 123 was not found"),
        ("unavailable-cameras", 123, RuntimeError, "PipeWire unavailable"),
        ("unavailable-cameras", None, RuntimeError, "PipeWire unavailable"),
    ],
    indirect=["media_service"],
)
def test_get_camera_reports_lookup_and_service_errors(
    media_service: tuple[str, "Queue[bytes]"],
    camera_id: int | None,
    error_type: type[Exception],
    message: str,
) -> None:
    async def discover() -> None:
        service = await Media.connect(media_service[0])
        with pytest.raises(error_type, match=message):
            await service.get_camera(camera_id=camera_id)

    asyncio.run(asyncio.wait_for(discover(), timeout=5))


def test_direct_construction_is_not_supported() -> None:
    with pytest.raises(TypeError):
        Media()


def test_connect_rejects_invalid_endpoint() -> None:
    async def connect() -> None:
        with pytest.raises(RuntimeError, match="health watch"):
            await Media.connect("http://[::1")

    asyncio.run(connect())


def test_stream_filter_defaults_leave_all_constraints_unset() -> None:
    filter = StreamFormatFilter()
    assert filter.resolution is None
    assert filter.pixel_format is None
    assert filter.frame_rate is None


def test_stream_filter_preserves_dimensions_and_exact_frame_rate() -> None:
    filter = StreamFormatFilter(
        resolution=Resolution(640, 480),
        pixel_format="RGB",
        frame_rate=FrameRate(30000, 1001),
    )
    assert (filter.resolution.width, filter.resolution.height) == (640, 480)
    assert filter.pixel_format == "RGB"
    assert (filter.frame_rate.numerator, filter.frame_rate.denominator) == (30000, 1001)


def test_stream_filter_requires_typed_constraints() -> None:
    with pytest.raises(TypeError):
        StreamFormatFilter(resolution=(640, 480))
    with pytest.raises(TypeError):
        StreamFormatFilter(frame_rate=30)


def test_stream_configuration_constructor_preserves_fields() -> None:
    target = "opaque/pipewire:target"
    camera_id = 7
    format = StreamFormat(
        resolution=Resolution(1920, 1080),
        pixel_format="NV12",
        frame_rate=FrameRate(30000, 1001),
    )

    configuration = StreamConfiguration(target, camera_id, format)

    assert configuration.target == target
    assert configuration.camera_id == camera_id
    assert configuration.format.pixel_format == format.pixel_format
    assert configuration.format.resolution.width == format.resolution.width
    assert configuration.format.resolution.height == format.resolution.height
    assert configuration.format.frame_rate.numerator == format.frame_rate.numerator
    assert configuration.format.frame_rate.denominator == format.frame_rate.denominator


def test_stream_configuration_api_is_exported() -> None:
    assert not hasattr(Camera, "supported_formats")
    assert callable(Media.get_stream_configurations)
    assert StreamConfiguration.__module__ == "cairn"
    assert StreamFormat.__module__ == "cairn"


def test_camera_types_are_exported_from_package() -> None:
    expected = {
        "Camera",
        "FrameRate",
        "Resolution",
        "StreamConfiguration",
        "StreamFormat",
        "StreamFormatFilter",
    }

    assert expected <= set(cairn.__all__)
    assert cairn.Camera is Camera
    assert cairn.FrameRate is FrameRate
    assert cairn.Resolution is Resolution
    assert cairn.StreamConfiguration is StreamConfiguration
    assert cairn.StreamFormat is StreamFormat
    assert cairn.StreamFormatFilter is StreamFormatFilter


def test_get_stream_configurations_exposes_filter_arguments() -> None:
    signature = inspect.signature(Camera.get_stream_configurations)

    assert list(signature.parameters) == [
        "self",
        "resolution",
        "pixel_format",
        "frame_rate",
    ]
    assert signature.parameters["resolution"].default is None
    assert signature.parameters["pixel_format"].default is None
    assert signature.parameters["frame_rate"].default is None


def test_stream_configuration_requires_all_fields() -> None:
    with pytest.raises(TypeError):
        StreamConfiguration()  # type: ignore[call-arg]


@pytest.mark.parametrize("entry_point", ["camera", "service"])
def test_get_stream_configurations_forwards_filters_and_converts_response(
    media_service: tuple[str, Any], entry_point: str,
) -> None:
    endpoint, requests = media_service

    async def discover() -> list[StreamConfiguration]:
        if entry_point == "camera":
            camera = await camera_from_service(endpoint)
            result = camera.get_stream_configurations(
                resolution=(1920, 1080),
                pixel_format="RGB",
                frame_rate=(30, 1),
            )
            assert inspect.isawaitable(result)
            return await asyncio.wait_for(result, timeout=5)

        service = await Media.connect(endpoint)
        return service.get_stream_configurations(
            7,
            StreamFormatFilter(
                resolution=Resolution(1920, 1080),
                pixel_format="RGB",
                frame_rate=FrameRate(30, 1),
            ),
        )

    configurations = asyncio.run(discover())
    request = camera_proto.StreamConfigurationRequest.FromString(
        requests.get(timeout=1)
    )

    assert request.camera_id == 7
    assert request.format.resolution == camera_proto.Resolution(width=1920, height=1080)
    assert request.format.pixel_format == "RGB"
    assert request.format.frame_rate == camera_proto.FrameRate(
        numerator=30, denominator=1
    )

    assert isinstance(configurations, list)
    assert len(configurations) == 1
    configuration = configurations[0]
    assert isinstance(configuration, StreamConfiguration)
    assert configuration.target == "52"
    assert configuration.camera_id == 7
    assert isinstance(configuration.format, StreamFormat)
    assert isinstance(configuration.format.resolution, Resolution)
    assert configuration.format.resolution.width == 1920
    assert configuration.format.resolution.height == 1080
    assert configuration.format.pixel_format == "RGB"
    assert isinstance(configuration.format.frame_rate, FrameRate)
    assert configuration.format.frame_rate.numerator == 30
    assert configuration.format.frame_rate.denominator == 1


@pytest.mark.parametrize("media_service", ["empty"], indirect=True)
def test_get_stream_configurations_returns_empty_list(
    media_service: tuple[str, Any],
) -> None:
    endpoint, _requests = media_service

    async def discover() -> None:
        camera = await camera_from_service(endpoint)
        service = await Media.connect(endpoint)
        assert await asyncio.wait_for(camera.get_stream_configurations(), timeout=5) == []
        assert service.get_stream_configurations(7) == []

    asyncio.run(discover())


@pytest.mark.parametrize("media_service", ["missing-format"], indirect=True)
def test_get_stream_configurations_rejects_missing_format(
    media_service: tuple[str, Any],
) -> None:
    endpoint, _requests = media_service

    async def discover() -> None:
        camera = await camera_from_service(endpoint)
        with pytest.raises(RuntimeError, match="missing its format"):
            await asyncio.wait_for(camera.get_stream_configurations(), timeout=5)
        service = await Media.connect(endpoint)
        with pytest.raises(RuntimeError, match="missing its format"):
            service.get_stream_configurations(7)

    asyncio.run(discover())
