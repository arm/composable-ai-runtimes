# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import ctypes
import time
from collections.abc import Iterator
from contextlib import contextmanager

import iceoryx2 as iox


def receive(pending: iox.PendingResponse) -> iox.Response:
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        response = pending.receive()
        if response is not None:
            return response
        time.sleep(0.001)
    raise AssertionError("native response timed out")


@contextmanager
def open_client(session_id: str) -> Iterator[iox.Client]:
    node = iox.NodeBuilder.new().create(iox.ServiceType.Ipc)
    client = (
        node.service_builder(iox.ServiceName.new(session_id))
        .request_response(ctypes.c_bool, iox.Slice[ctypes.c_uint8])
        .open()
        .client_builder()
        .max_active_requests(1)
        .create()
    )
    try:
        yield client
    finally:
        client.delete()


def send_request(client: iox.Client, include_frame: bool = True) -> iox.PendingResponse:
    request = client.loan_uninit()
    request.payload().contents.value = include_frame
    return request.assume_init().send()


@contextmanager
def request_and_retain_response(
    client: iox.Client, include_frame: bool = True
) -> Iterator[iox.Response]:
    pending = send_request(client, include_frame)
    try:
        response = receive(pending)
    finally:
        pending.delete()
    try:
        yield response
    finally:
        response.delete()
