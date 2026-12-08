# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import pytest
from cairn.perception import (
    BoxDetections,
    CoordinateUnits,
    ImageSpace,
    PerceptionResult,
)

PIXELS_PACKET = bytes.fromhex(
    "18000000464c5744000000000c001400040008000c0010000c0000007c000000"
    "6000000050000000040000004000000038666463633965353238343437363964"
    "3230386562393230613838336232333532376635353663313730393537323030"
    "376262373730653933363738333961350000000005000000312e302e30000000"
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
    "6000000050000000040000004000000038666463633965353238343437363964"
    "3230386562393230613838336232333532376635353663313730393537323030"
    "376262373730653933363738333961350000000005000000312e302e30000000"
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
    "6000000050000000040000004000000038666463633965353238343437363964"
    "3230386562393230613838336232333532376635353663313730393537323030"
    "376262373730653933363738333961350000000005000000312e302e30000000"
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


def test_decode_maps_box_detection_fields() -> None:
    result = PerceptionResult.decode(PIXELS_PACKET)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.class_id == 3
    assert detection.text == "car"
    assert detection.confidence == pytest.approx(0.875)
    box = detection.bounding_box
    assert box is not None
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
    assert detection.bounding_box is not None
    assert detection.bounding_box.space is None


@pytest.mark.parametrize(
    ("packet", "unit_type"),
    (
        pytest.param(PIXELS_PACKET, CoordinateUnits.Pixels, id="pixels"),
        pytest.param(
            BOX_DETECTIONS_WITHOUT_IMAGE_SPACE_PACKET,
            CoordinateUnits.Normalized,
            id="normalized",
        ),
    ),
)
def test_decode_maps_box_units(packet: bytes, unit_type: type[CoordinateUnits]) -> None:
    result = PerceptionResult.decode(packet)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.bounding_box is not None
    assert isinstance(detection.bounding_box.units, unit_type)


def test_decode_preserves_unknown_coordinate_units() -> None:
    result = PerceptionResult.decode(BOX_DETECTIONS_WITH_UNKNOWN_UNITS_PACKET)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.bounding_box is not None
    units = detection.bounding_box.units
    assert isinstance(units, CoordinateUnits.Unknown)
    assert units.value == 99


@pytest.mark.parametrize(
    ("packet", "class_id"),
    (
        pytest.param(BOX_DETECTIONS_WITHOUT_IMAGE_SPACE_PACKET, None, id="absent"),
        pytest.param(BOX_DETECTIONS_WITH_UNKNOWN_UNITS_PACKET, 0, id="zero"),
    ),
)
def test_decode_preserves_optional_class_id(
    packet: bytes, class_id: int | None
) -> None:
    result = PerceptionResult.decode(packet)

    (payload,) = result.entries
    assert isinstance(payload, BoxDetections)
    assert payload.detections is not None
    (detection,) = payload.detections
    assert detection.class_id == class_id
