# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from collections.abc import Iterator
from contextlib import contextmanager

from perception_service.gstreamer.glib_dispatcher import GLibTaskDispatcher
from perception_service.gstreamer.result_server import PerceptionResultServer
from perception_service.gstreamer.runtime import GStreamerRuntime
from perception_service.pipeline_manager import PipelineManager
from perception_service.pipeline_store import PipelineStore
from perception_service.pipeline_types import RuntimePipelineEvent, RuntimePipelineEventKind


@contextmanager
def pipeline_resources() -> Iterator[tuple[PipelineManager, PerceptionResultServer]]:
    runtime = GStreamerRuntime(GLibTaskDispatcher())
    results = None
    try:
        manager = PipelineManager(runtime, PipelineStore())

        def on_result_failure(session_id: str, message: str) -> None:
            manager.handle_runtime_event(
                RuntimePipelineEvent(session_id, RuntimePipelineEventKind.ERROR, message)
            )

        results = PerceptionResultServer(on_failure=on_result_failure)
        yield manager, results
    finally:
        # A failed worker join must leave its pipeline and reader intact.
        if results is not None:
            results.close()
        runtime.close()
