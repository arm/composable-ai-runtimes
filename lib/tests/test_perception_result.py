# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import pytest
from cairn import perception
from cairn.perception import (
    AudioWindows,
    BoxDetections,
    CameraContacts,
    Classifications,
    ExternalPayload,
    FrameContext,
    GazeMeasurements,
    ImageSpace,
    InstanceSegmentationMasks,
    InvalidEnvelopeError,
    MalformedKnownPayload,
    ObjectEmbeddings,
    ObjectTracks,
    PerceptionPayload,
    PerceptionResult,
    PerceptionResultError,
    PerformanceMeasurements,
    PersonPresences,
    PitchEstimates,
    ProducerIdentityError,
    SegmentationMasks,
    SemanticSegmentationMasks,
    TrackTraces,
    TurnDetections,
    UnexpectedProducerError,
    UnknownPayload,
    UnsupportedPayloadSchemaVersionError,
    UnsupportedProducerVersionError,
    VoiceActivityDetections,
)

# Serialized with open_perception_kit 1.2.0.
PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b697400010000000c000000"
    "08001400080004000800000010000000d8112c21bb95132d0000000010010000"
    "1800000042444554000000000c000c0000000000040008000c000000bc000000"
    "04000000010000001400000000000e0014000000040008000c0010000e000000"
    "280000000000603f0300000004000000030000006361720000000e001a000400"
    "08000c00100014000e0000000000003e0000803e0000003f0000403f18000000"
    "0000120038000c000400080014001c0024002c001200000080020000e0010000"
    "2a00000000000000000000000000c03f000000000000d03f000000000000e83f"
    "000000000000e03f000000000c0010000400080000000c000c00000028000000"
    "140000000400000006000000696e66657230000008000000796f6c6f7631316e"
    "00000000070000006669787475726500"
)
BOX_DETECTIONS_WITHOUT_IMAGE_SPACE_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b697400010000000c000000"
    "0800100008000400080000000c000000d8112c21bb95132dbc00000014000000"
    "424445540c000c0000000000040008000c0000006c0000000400000001000000"
    "1400000000000e00100000000400080000000c000e000000240000000000603f"
    "0400000003000000636172001000180008000c00100014000000070010000000"
    "000000010000003e0000803e0000003f0000403f0c0010000400080000000c00"
    "0c00000028000000140000000400000006000000696e66657230000008000000"
    "796f6c6f7631316e00000000070000006669787475726500"
)

BOX_DETECTIONS_WITH_UNKNOWN_UNITS_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b697400010000000c000000"
    "08001400080004000800000010000000d8112c21bb95132d0000000010010000"
    "14000000424445540c000c0000000000040008000c000000c000000004000000"
    "010000001400000000000e0014000000040008000c0010000e00000028000000"
    "0000603f0000000004000000030000006361720010001e0008000c0010001400"
    "1800070010000000000000630000003e0000803e0000003f0000403f18000000"
    "0000120038000c000400080014001c0024002c001200000080020000e0010000"
    "2a00000000000000000000000000c03f000000000000d03f000000000000e83f"
    "000000000000e03f000000000c0010000400080000000c000c00000028000000"
    "140000000400000006000000696e66657230000008000000796f6c6f7631316e"
    "00000000070000006669787475726500"
)
ALL_PAYLOAD_TYPES_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b69740011000000a4040000"
    "700400004404000018040000ec030000c003000094030000680300003c030000"
    "c80200001c020000a001000034010000880000005c0000003000000004000000"
    "a8fbffff10000000526dd27190cc613a00000000100000000c00000050544348"
    "0400040004000000d0fbffff10000000def139e933d8c8680000000010000000"
    "0c000000505052530400040004000000f8fbffff1000000042699b1ad987e569"
    "00000000100000000c00000043434f4e040004000400000020fcffff10000000"
    "74193c376be0876e0000000090000000140000004157494e0c00080000000000"
    "000004000c00000004000000010000001c00000018004000000008000c001400"
    "10001c0024002c003400070018000000000000014400000034000000803e0000"
    "0300000000000000000200000000000000040000000000000048e80100000000"
    "0090d00300000000000000000700000073657373696f6e00030000006d696300"
    "c8fcffff1000000048cb9c585ea5d9630000000050000000140000005455524e"
    "0c00080000000000000004000c00000004000000010000001400000000000e00"
    "1c000000080007000c0014000e000000000000010000403f0002000000000000"
    "000400000000000030fdffff10000000e03687d157c6ed410000000060000000"
    "1800000056414354000000000c00080000000000000004000c00000004000000"
    "01000000180000001400240000000800060000000c0014001c00070014000000"
    "000001010000603f000200000000000000000000000000000048e80100000000"
    "60ffffff0c000000f75c30f01e31f3698c000000140000004953474d0c000800"
    "00000000000004000c00000004000000010000001400000000000e0014000000"
    "040008000c0010000e00000038000000030000000000403f100000000c001000"
    "0400000008000c000c0000000000803f000000400000803f0c00140008000c00"
    "070010000c000000000000010200000001000000040000000200000000030000"
    "0800100008000400080000000c000000b4d838d286afd8015c00000014000000"
    "5353474d0c00080000000000000004000c00000004000000010000000c000000"
    "080008000000040008000000100000000c00140008000c00070010000c000000"
    "000000010200000001000000040000000200000000030000c0feffff10000000"
    "ab68dfec2133ba6900000000100000000c000000545243450400040004000000"
    "e8feffff10000000448e8ebd5f576a2b00000000100000000c00000053474d53"
    "040004000400000010ffffff1000000018460111d2d6b8240000000010000000"
    "0c000000475a4d53040004000400000038ffffff10000000d9adf98173378024"
    "00000000100000000c000000504d4554040004000400000060ffffff10000000"
    "41454e5f0870c64900000000100000000c00000054524b530400040004000000"
    "88ffffff100000004b5a29549781f35400000000100000000c000000454d4245"
    "0400040004000000b0ffffff100000004cc1550201f5cf480000000010000000"
    "0c000000464354580400040004000000d8ffffff1000000068513544039cd62e"
    "00000000100000000c000000434c534604000400040000000800140008000400"
    "0800000010000000d8112c21bb95132d00000000100000000c00000042444554"
    "0400040004000000"
)
SDK_NAME = b"open_perception_kit"
SDK_VERSION = b"1.2.0"
SCHEMA_DIGEST = b"1e57f74e21d07ac09615e74d4ac24fc7c36d9efd0c3a272b06d96844c1625b87"
BOX_DETECTIONS_ID = 3_248_104_387_212_218_840
UNKNOWN_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b697400010000000c000000"
    "0800100008000400080000000c00000001000000000000000900000075736572"
    "2d626c6f62000000"
)
UNSUPPORTED_SCHEMA_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000031653537663734653231643037616330"
    "3936313565373464346163323466633763333664396566643063336132373262"
    "303664393638343463313632356238370000000005000000312e322e30000000"
    "130000006f70656e5f70657263657074696f6e5f6b697400010000000c000000"
    "08001400080004000800000010000000d8112c21bb95132d0000000018000000"
    "100000004244455408000800040006000800000002000700"
)
EXTERNAL_PAYLOAD_ID = 15_173_348_289_903_558_460
EXTERNAL_PACKET = UNKNOWN_PACKET.replace(
    (1).to_bytes(8, "little"),
    EXTERNAL_PAYLOAD_ID.to_bytes(8, "little"),
    1,
)


def replace_once(packet: bytes, old: bytes, new: bytes) -> bytes:
    assert len(old) == len(new)
    assert packet.count(old) == 1
    return packet.replace(old, new, 1)


def clear_string(packet: bytes, value: bytes) -> bytes:
    mutable = bytearray(packet)
    offset = mutable.index(value)
    mutable[offset - 4 : offset + 1] = b"\0" * 5
    return bytes(mutable)


def test_result_error_hierarchy_is_exposed_by_perception_module() -> None:
    assert issubclass(PerceptionResultError, ValueError)

    error_types = {PerceptionResultError}
    pending = [PerceptionResultError]
    while pending:
        error_type = pending.pop()
        subclasses = error_type.__subclasses__()
        error_types.update(subclasses)
        pending.extend(subclasses)

    for error_type in error_types:
        assert error_type.__module__ == "cairn.perception"
        assert getattr(perception, error_type.__name__) is error_type


@pytest.mark.parametrize(
    ("entry_index", "payload_type"),
    (
        pytest.param(0, BoxDetections, id="box-detections"),
        pytest.param(1, Classifications, id="classifications"),
        pytest.param(2, FrameContext, id="frame-context"),
        pytest.param(3, ObjectEmbeddings, id="object-embeddings"),
        pytest.param(4, ObjectTracks, id="object-tracks"),
        pytest.param(5, PerformanceMeasurements, id="performance-measurements"),
        pytest.param(6, GazeMeasurements, id="gaze-measurements"),
        pytest.param(7, SegmentationMasks, id="segmentation-masks"),
        pytest.param(8, TrackTraces, id="track-traces"),
        pytest.param(12, TurnDetections, id="TurnDetections"),
        pytest.param(11, VoiceActivityDetections, id="VoiceActivityDetections"),
        pytest.param(10, InstanceSegmentationMasks, id="InstanceSegmentationMasks"),
        pytest.param(9, SemanticSegmentationMasks, id="SemanticSegmentationMasks"),
        pytest.param(13, AudioWindows, id="audio-windows"),
        pytest.param(14, CameraContacts, id="camera-contacts"),
        pytest.param(15, PersonPresences, id="person-presences"),
        pytest.param(16, PitchEstimates, id="pitch-estimates"),
    ),
)
def test_decode_returns_expected_python_payload_type(
    entry_index: int,
    payload_type: type[PerceptionPayload],
) -> None:
    result = PerceptionResult.decode(ALL_PAYLOAD_TYPES_PACKET)

    assert isinstance(result.entries, tuple)
    assert len(result.entries) == 17
    payload = result.entries[entry_index]
    assert type(payload) is payload_type
    assert isinstance(payload, PerceptionPayload)
    assert payload.__class__.__module__ == "cairn.perception"


def test_decode_maps_box_detection_fields() -> None:
    result = PerceptionResult.decode(PACKET)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert (payload.schema_major, payload.schema_minor) == (1, 0)
    layer = payload.layer
    assert layer is not None
    assert (layer.engine, layer.model, layer.infer_element_id) == (
        "fixture",
        "yolov11n",
        "infer0",
    )
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.class_id == 3
    assert detection.text == "car"
    assert detection.confidence == pytest.approx(0.875)
    box = detection.bounding_box
    assert box is not None
    assert isinstance(box.units, perception.CoordinateUnits.Pixels)
    assert (box.x, box.y, box.width, box.height) == pytest.approx(
        (0.125, 0.25, 0.5, 0.75)
    )
    space = box.space
    assert isinstance(space, ImageSpace)
    assert (space.frame_id, space.width, space.height) == (42, 640, 480)
    assert (
        space.origin_x,
        space.origin_y,
        space.extent_width,
        space.extent_height,
    ) == pytest.approx((0.125, 0.25, 0.75, 0.5))


def test_decode_preserves_absent_image_space() -> None:
    result = PerceptionResult.decode(BOX_DETECTIONS_WITHOUT_IMAGE_SPACE_PACKET)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.class_id is None
    assert detection.bounding_box is not None
    assert detection.bounding_box.space is None
    assert isinstance(
        detection.bounding_box.units, perception.CoordinateUnits.Normalized
    )


def test_decode_preserves_unknown_coordinate_units() -> None:
    result = PerceptionResult.decode(BOX_DETECTIONS_WITH_UNKNOWN_UNITS_PACKET)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.class_id == 0
    assert detection.bounding_box is not None
    units = detection.bounding_box.units
    assert isinstance(units, perception.CoordinateUnits.Unknown)
    assert units.value == 99


def test_decode_raises_dedicated_invalid_envelope_error() -> None:
    packet = b"not-an-envelope"

    with pytest.raises(InvalidEnvelopeError) as caught:
        PerceptionResult.decode(packet)

    error = caught.value
    assert isinstance(error, PerceptionResultError)
    assert error.packet == packet
    assert "invalid Perception result envelope" in str(error)


def test_decode_preserves_unknown_id_and_bytes() -> None:
    result = PerceptionResult.decode(UNKNOWN_PACKET)

    assert len(result.entries) == 1
    payload = result.entries[0]
    assert type(payload) is UnknownPayload
    assert isinstance(payload, PerceptionPayload)
    assert payload.id == 1
    assert payload.bytes == b"user-blob"


def test_decode_preserves_external_key_and_bytes_separately() -> None:
    result = PerceptionResult.decode(EXTERNAL_PACKET)

    assert len(result.entries) == 1
    payload = result.entries[0]
    assert type(payload) is ExternalPayload
    assert isinstance(payload, PerceptionPayload)
    assert payload.id == EXTERNAL_PAYLOAD_ID
    assert payload.bytes == b"user-blob"


def test_decode_preserves_malformed_known_payload_details() -> None:
    packet = replace_once(
        UNKNOWN_PACKET,
        (1).to_bytes(8, "little"),
        BOX_DETECTIONS_ID.to_bytes(8, "little"),
    )

    result = PerceptionResult.decode(packet)

    assert len(result.entries) == 1
    payload = result.entries[0]
    assert type(payload) is MalformedKnownPayload
    assert isinstance(payload, PerceptionPayload)
    assert payload.id == BOX_DETECTIONS_ID
    assert payload.expected_type == "open_perception_kit.metadata.BoxDetections"
    assert payload.bytes == b"user-blob"
    assert payload.detail


def test_decode_reports_unsupported_payload_schema_version() -> None:
    packet = UNSUPPORTED_SCHEMA_PACKET

    with pytest.raises(UnsupportedPayloadSchemaVersionError) as caught:
        PerceptionResult.decode(packet)

    error = caught.value
    assert error.packet == packet
    assert error.payload_type == "open_perception_kit.metadata.BoxDetections"
    assert (error.schema_major, error.schema_minor) == (2, 7)
    assert error.supported_schema_major == 1


@pytest.mark.parametrize(
    ("incompatible_packet", "error_type", "message"),
    (
        pytest.param(
            clear_string(PACKET, SDK_NAME),
            UnexpectedProducerError,
            "unexpected Perception result producer",
            id="missing-identity",
        ),
        pytest.param(
            replace_once(PACKET, SDK_NAME, b"Open_perception_kit"),
            UnexpectedProducerError,
            "unexpected Perception result producer",
            id="malformed-identity",
        ),
        pytest.param(
            replace_once(PACKET, SDK_NAME, b"open_perception_kix"),
            UnexpectedProducerError,
            "unexpected Perception result producer",
            id="unexpected-producer",
        ),
        pytest.param(
            replace_once(PACKET, SDK_VERSION, b"9.9.9"),
            UnsupportedProducerVersionError,
            "unsupported Perception producer version",
            id="unsupported-version",
        ),
    ),
)
def test_decode_raises_distinct_producer_errors_with_identity_fields(
    incompatible_packet: bytes,
    error_type: type[ProducerIdentityError],
    message: str,
) -> None:
    with pytest.raises(error_type) as caught:
        PerceptionResult.decode(incompatible_packet)

    error = caught.value
    assert isinstance(error, ProducerIdentityError)
    assert error.packet == incompatible_packet
    assert message in str(error)
    assert error.received_sdk_version in ("9.9.9", SDK_VERSION.decode())
    assert error.received_schema_digest == SCHEMA_DIGEST.decode()


def test_decode_accepts_different_schema_digest() -> None:
    packet = replace_once(PACKET, SCHEMA_DIGEST, b"a" * 64)
    assert isinstance(PerceptionResult.decode(packet).entries[0], BoxDetections)


def test_decode_requires_bytes() -> None:
    with pytest.raises(TypeError):
        PerceptionResult.decode(bytearray(PACKET))  # type: ignore[arg-type]


def test_decode_preserves_new_segmentation_and_audio_fields() -> None:
    result = PerceptionResult.decode(ALL_PAYLOAD_TYPES_PACKET)
    semantic, instance, voice, turn = result.entries[9:13]
    assert isinstance(semantic, SemanticSegmentationMasks)
    assert semantic.masks is not None
    bitmap = semantic.masks[0].bitmap
    assert bitmap is not None
    assert (bitmap.width, bitmap.height) == (2, 1)
    assert isinstance(bitmap.encoding, perception.BitmapEncoding.Uint8)
    assert bitmap.pixels == b"\x00\x03"
    assert isinstance(instance, InstanceSegmentationMasks)
    assert instance.masks is not None
    mask = instance.masks[0]
    assert mask.bounding_box is not None
    assert (mask.class_id, mask.confidence, mask.bounding_box.width) == (3, 0.75, 2)
    assert mask.bitmap is not None
    assert mask.bitmap.pixels == b"\x00\x03"

    assert isinstance(voice, VoiceActivityDetections)
    assert voice.detections is not None
    speech = voice.detections[0]
    assert (speech.speech_probability, speech.speech_active) == (0.875, True)
    assert (speech.window_start_sample, speech.window_end_sample) == (0, 512)
    assert (speech.window_start_timestamp_ns, speech.window_end_timestamp_ns) == (
        0,
        32000000,
    )
    assert speech.discontinuity
    assert isinstance(turn, TurnDetections)
    assert turn.detections is not None
    assessment = turn.detections[0]
    assert (assessment.turn_probability, assessment.turn_complete) == (0.75, True)
    assert (assessment.window_start_sample, assessment.window_end_sample) == (512, 1024)
    assert assessment.window_start_timestamp_ns is None
    assert assessment.window_end_timestamp_ns is None
    assert not assessment.discontinuity


def test_decode_rejects_previous_sdk_version() -> None:
    packet = replace_once(PACKET, SDK_VERSION, b"0.1.1")
    with pytest.raises(UnsupportedProducerVersionError):
        PerceptionResult.decode(packet)
