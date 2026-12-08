#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

set -euo pipefail

if (($# != 1)); then
  echo "Usage: $0 BUILD_DIRECTORY (requires cmake, curl and a C++ compiler)" >&2
  exit 2
fi

# FlatBuffers 25.9.23; keep the generator version check aligned when upgrading.
source_revision=edbe17738352418245d7228e7fd9f12c3ddc34c4
expected_sha256=8304ad71a6c5907f96123ec294456a2d92afa08fdd9bb2c27cd5f4ee856e101b

# Own a fresh directory so extraction cannot overwrite unrelated files.
mkdir "$1"
build_root=$(cd "$1" && pwd)
archive="$build_root/source.tar.gz"

curl --fail --location --retry 3 \
  "https://github.com/google/flatbuffers/archive/$source_revision.tar.gz" \
  --output "$archive"

checksum_output=$(cmake -E sha256sum "$archive")
actual_sha256=${checksum_output%% *}

if [[ "$actual_sha256" != "$expected_sha256" ]]; then
  echo 'FlatBuffers source checksum mismatch.' >&2
  exit 1
fi

tar -xzf "$archive" -C "$build_root" --strip-components=1

cmake -S "$build_root" -B "$build_root/build" \
  -DCMAKE_BUILD_TYPE=Release \
  -DFLATBUFFERS_BUILD_TESTS=OFF \
  -DFLATBUFFERS_BUILD_FLATLIB=OFF

cmake --build "$build_root/build" --target flatc --parallel 2
