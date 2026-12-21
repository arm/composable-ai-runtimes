# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Check reviewed iceoryx2 inputs, release notices, and the built wheel's SBOM."""

import argparse
import hashlib
import json
import tomllib
from pathlib import Path

REVIEW = Path("services/perception/licenses/iceoryx2-review.json")


def read_json(path: Path) -> dict:
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError) as error:
        raise ValueError(f"Cannot read {path}: {error}") from error


def check_hash(path: Path, expected: str) -> None:
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"{path}: changed since review; review iceoryx2 notices before updating hashes")


def inventory_hash(document: dict) -> str:
    components = [
        {key: component.get(key) for key in ("name", "version", "hashes", "licenses")}
        for component in [document["metadata"]["component"], *document["components"]]
    ]
    components.sort(key=lambda component: (component["name"], component["version"]))
    return hashlib.sha256(json.dumps(components, sort_keys=True).encode()).hexdigest()


def verify(workspace: Path, notices: Path | None = None, sbom: Path | None = None) -> None:
    review = read_json(workspace / REVIEW)
    for filename, digest in review["inputs"].items():
        check_hash(workspace / filename, digest)

    lock = tomllib.loads((workspace / "uv.lock").read_text())
    packages = [package for package in lock["package"] if package["name"] == "iceoryx2"]
    if len(packages) != 1 or packages[0]["version"] != review["version"]:
        raise ValueError("iceoryx2 version changed; review its release notices")
    if packages[0]["sdist"] != review["source"]:
        raise ValueError("iceoryx2 source archive changed since review")

    project = tomllib.loads((workspace / "services/perception/pyproject.toml").read_text())
    if f'iceoryx2=={review["version"]}' not in project["project"]["dependencies"]:
        raise ValueError("Perception must pin the reviewed iceoryx2 version")

    dockerfile = (workspace / "services/perception/Dockerfile").read_text()
    if f'ARG RUST_IMAGE=docker.io/library/rust:{review["rust_version"]}-' not in dockerfile:
        raise ValueError("Rust image version changed; review its runtime notices")

    if notices is not None:
        files = {str(path.relative_to(notices)) for path in notices.rglob("*") if path.is_file()}
        if files != set(review["notices"]):
            raise ValueError("Missing or unexpected iceoryx2 notice files")
        for filename, digest in review["notices"].items():
            check_hash(notices / filename, digest)

    if sbom is not None and inventory_hash(read_json(sbom)) != review["wheel_inventory_sha256"]:
        raise ValueError("The built wheel's Rust dependencies differ from the reviewed inventory")

    print("iceoryx2 notice review checks passed")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("--notices", type=Path, help="Collected or extracted image notices")
    parser.add_argument("--sbom", type=Path, help="All-target SBOM extracted from the built image")
    args = parser.parse_args()

    try:
        verify(args.workspace, args.notices, args.sbom)
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.exit(1, f"iceoryx2 verification failed: {error}\n")


if __name__ == "__main__":
    main()
