#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Generate PerceptionInferenceResult bindings and binary schemas with pinned flatc."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

FLATC_VERSION = "25.9.23"
REPO_ROOT = Path(__file__).resolve().parents[3]
SCHEMA_FILE = REPO_ROOT / "services/perception/schemas/perception_inference_result.fbs"
PYTHON_PACKAGE = Path("perception_service/generated")
PYTHON_OUTPUT = REPO_ROOT / "services/perception/src" / PYTHON_PACKAGE
RUST_OUTPUT = REPO_ROOT / "lib/crates/cairn-perception/src/generated/inference_result"


def read_artifacts(directory: Path) -> dict[Path, bytes]:
    return {
        path.relative_to(directory): path.read_bytes()
        for path in directory.rglob("*")
        if path.is_file() and "__pycache__" not in path.relative_to(directory).parts
    }


def changed_files(source: Path, destination: Path) -> list[Path]:
    expected, actual = read_artifacts(source), read_artifacts(destination)
    return [
        destination / path
        for path in sorted(expected.keys() | actual.keys())
        if expected.get(path) != actual.get(path)
    ]


def generate_artifacts(flatc: str, temporary: Path) -> tuple[Path, Path]:
    version = subprocess.check_output([flatc, "--version"], text=True).strip()
    if version != f"flatc version {FLATC_VERSION}":
        raise ValueError(f"Expected flatc version {FLATC_VERSION}, got {version}.")

    schema = SCHEMA_FILE.stem
    command = [flatc, "--rust", "--python", "--binary", "--schema", "-o"]
    subprocess.run(
        [*command, str(temporary), SCHEMA_FILE.name],
        cwd=SCHEMA_FILE.parent,
        check=True,
    )

    python_artifacts_dir = temporary / PYTHON_PACKAGE
    shutil.copyfile(
        temporary / f"{schema}.bfbs",
        python_artifacts_dir / "inference_result" / f"{schema}.bfbs",
    )

    rust_artifacts_dir = temporary / "rust"
    rust_artifacts_dir.mkdir()
    for name in (f"{schema}_generated.rs", f"{schema}.bfbs"):
        shutil.copyfile(temporary / name, rust_artifacts_dir / name)

    return python_artifacts_dir, rust_artifacts_dir


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="Check without writing files"
    )
    args = parser.parse_args()
    flatc = os.environ.get("FLATC", "flatc")
    differences: list[Path] = []
    try:
        with tempfile.TemporaryDirectory() as temporary:
            python_artifacts_dir, rust_artifacts_dir = generate_artifacts(
                flatc, Path(temporary)
            )
            for source, destination in (
                (python_artifacts_dir, PYTHON_OUTPUT),
                (rust_artifacts_dir, RUST_OUTPUT),
            ):
                if not args.check:
                    shutil.copytree(source, destination, dirs_exist_ok=True)
                differences.extend(changed_files(source, destination))
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"Generation failed: {error}", file=sys.stderr)
        return 1

    for path in differences:
        print(f"Stale or unexpected artifact: {path}", file=sys.stderr)
    if differences:
        print(
            "PerceptionInferenceResult artifacts differ. Regenerate and review unexpected files.",
            file=sys.stderr,
        )
        return 1
    print("PerceptionInferenceResult artifacts are current.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
