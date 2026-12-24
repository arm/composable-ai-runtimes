# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from typing import TypeVar

import numpy as np
from numpy.typing import NDArray

__all__ = ["_Format_co", "_Frame_co"]

_Frame_co = TypeVar(
    "_Frame_co",
    bound=NDArray[np.uint8] | None,
    covariant=True,
    default=NDArray[np.uint8] | None,
)
_Format_co = TypeVar("_Format_co", bound=str | None, covariant=True, default=str | None)
