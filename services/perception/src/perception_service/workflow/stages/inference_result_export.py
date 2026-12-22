# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from perception_service._proto.perception.v1.perception_pb2 import (
    RESOLVED_STAGE_ROLE_OUTPUT,
    ValidationIssue,
)
from perception_service.workflow.stage import StageDefinition


INFERENCE_RESULT_EXPORT_SINK = "inference_result_export_sink"


class InferenceResultExportStageDefinition(StageDefinition):
    name = "inferenceresultexport"
    role = RESOLVED_STAGE_ROLE_OUTPUT

    def validate(self) -> tuple[bool, list[ValidationIssue]]:
        return True, []

    def construct(self) -> tuple[str, ...]:
        return (
            "tee name=inference_result_export "
            "inference_result_export. ! queue name=inference_result_export_queue "
            "max-size-buffers=1 max-size-bytes=0 "
            "max-size-time=0 leaky=downstream ! videoconvert ! "
            'capsfilter name=inference_result_export_caps '
            'caps="video/x-raw,format={BGRA,RGBA,BGR,RGB,GRAY8}" ! '
            f"appsink name={INFERENCE_RESULT_EXPORT_SINK} max-buffers=1 drop=true "
            "sync=false async=false wait-on-eos=false emit-signals=false "
            "inference_result_export. ! queue",
        )

    def to_resolved_stage(self) -> None:
        return None
