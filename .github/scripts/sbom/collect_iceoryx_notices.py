# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Prepare Perception release notices before building an image; never builds iceoryx2."""

import argparse
import shutil
import subprocess
import tarfile
import tomllib
from pathlib import Path
from urllib.request import urlopen

from verify_iceoryx_notices import REVIEW, check_hash, read_json, verify

LICENSES = {
    "LICENSE-MIT": "23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3",
    "LICENSE-APACHE": "62c7a1e35f56406896d7aa7ca52d0cc0d272ac022b5d2796e7d6905db8a3636a",
}


def collect(workspace: Path, work: Path) -> None:
    verify(workspace)
    review = read_json(workspace / REVIEW)
    notice_config = workspace / ".github/scripts/rust-notices"
    toolchain = (notice_config / "toolchain.env").read_text()
    rust_version = subprocess.check_output(["rustc", "--version"], text=True).split()[1]
    about_version = subprocess.check_output(["cargo", "about", "--version"], text=True).split()[-1]
    if f"RUSTUP_TOOLCHAIN={rust_version}\n" not in toolchain:
        raise ValueError("Use the Rust toolchain pinned in rust-notices/toolchain.env")
    if f"CARGO_ABOUT_VERSION={about_version}\n" not in toolchain:
        raise ValueError("Use the pinned cargo-about version")

    source_record = review["source"]
    version = review["version"]

    work.mkdir(parents=True)
    archive = work / "source.tar.gz"
    with urlopen(source_record["url"], timeout=60) as response:
        archive.write_bytes(response.read())
    check_hash(archive, source_record["hash"].removeprefix("sha256:"))

    with tarfile.open(archive) as source:
        source.extractall(work, filter="data")

    source_root = work / f"iceoryx2-{version}"
    project = tomllib.loads((source_root / "pyproject.toml").read_text())["tool"]["maturin"]
    manifest = source_root / project["manifest-path"]
    selection = ["--manifest-path", str(manifest), "--features", " ".join(project["features"])]

    # The sdist omits these upstream texts. Hash-check them before collecting notices.
    upstream = f"https://raw.githubusercontent.com/eclipse-iceoryx/iceoryx2/v{version}"
    for filename, digest in LICENSES.items():
        with urlopen(f"{upstream}/{filename}", timeout=60) as response:
            (source_root / filename).write_bytes(response.read())
        check_hash(source_root / filename, digest)

    subprocess.run(
        ["cargo", "metadata", "--format-version", "1", *selection],
        check=True,
        stdout=subprocess.DEVNULL,
    )

    notices = workspace / "services/perception/notices/iceoryx2-rust"
    notices.mkdir(parents=True, exist_ok=True)

    config = work / "about.toml"
    config.write_text(
        (notice_config / "about.toml").read_text()
        + '\n[enum-iterator]\naccepted = ["0BSD"]\n'
        + '[enum-iterator-derive]\naccepted = ["0BSD"]\n'
    )
    subprocess.run(
        [
            "cargo", "about", "generate", "--locked", "--fail",
            *selection, "--target", review["target"],
            "--config", str(config), str(notice_config / "about.hbs"),
            "-o", str(notices / "THIRD_PARTY_NOTICES.txt"),
        ],
        check=True,
    )

    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    rust_docs = Path(sysroot) / "share/doc/rust"
    shutil.copyfile(rust_docs / "COPYRIGHT-library.html", notices / "COPYRIGHT-library.html")
    shutil.copytree(rust_docs / "licenses", notices / "licenses", dirs_exist_ok=True)

    verify(workspace, notices)
    print(f"Collected release notices in {notices}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("work", type=Path, help="New temporary directory for source and generation outputs")
    args = parser.parse_args()

    try:
        collect(args.workspace.resolve(), args.work.resolve())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"iceoryx2 collection failed: {error}\n")


if __name__ == "__main__":
    main()
