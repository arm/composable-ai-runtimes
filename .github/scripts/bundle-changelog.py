# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Generate component changelogs for the versions selected by an SDK bundle."""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

import jsonschema
import yaml
from packaging.version import Version

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
RELEASE_CONFIG = REPOSITORY_ROOT / ".github/workflows/release-config"
VERSION_PATTERN = r"(0|[1-9][0-9]*)(\.(0|[1-9][0-9]*)){2}"
COMPONENT_PATHS: dict[str, tuple[str, ...]] = {
    "rust": (
        "lib/crates/cairn/**",
        "lib/crates/cairn-media/**",
        "lib/crates/cairn-notification/**",
        "lib/crates/cairn-perception/**",
        "lib/Cargo.toml",
        "lib/Cargo.lock",
        "lib/.cargo/**",
        "lib/rust-toolchain.toml",
    ),
    # The Python package includes bindings to the Rust SDK.
    "python": ("lib/**",),
    "media": ("services/media/**",),
    "messaging": ("services/messaging/**",),
    "perception": (
        "services/perception/**",
        # Shared workspace inputs copied by the Perception image build.
        "pyproject.toml",
        "uv.lock",
        "lib/pyproject.toml",
    ),
}


def git(*arguments: str) -> str:
    """Read Git output from this checkout, leaving command errors in the CI log."""
    return subprocess.run(
        ["git", *arguments],
        cwd=REPOSITORY_ROOT,
        check=True,
        stdout=subprocess.PIPE,
        encoding="utf-8",
    ).stdout.strip()


def get_latest_tags(
    tag_prefix: str, version: str, tags: list[str]
) -> tuple[str, str | None]:
    """Select the configured tag and the highest lower version of that component."""
    current_tag = f"{tag_prefix}{version}"
    if current_tag not in tags:
        raise ValueError(
            f"Required component tag {current_tag!r} is missing from this checkout. "
            "Fetch the component release tags and check the bundle configuration."
        )
    current_version = Version(version)
    previous_tags = {
        Version(tag.removeprefix(tag_prefix)): tag
        for tag in tags
        if re.fullmatch(re.escape(tag_prefix) + VERSION_PATTERN, tag)
        and Version(tag.removeprefix(tag_prefix)) < current_version
    }
    previous_tag = previous_tags[max(previous_tags)] if previous_tags else None
    return current_tag, previous_tag


def component_changelog(
    current_tag: str,
    previous_tag: str | None,
    include_paths: tuple[str, ...],
    cliff_config: Path,
) -> str:
    current_commit = git("rev-parse", "--verify", f"refs/tags/{current_tag}^{{commit}}")
    if previous_tag is None:
        commit_range = current_commit
        description = f"Initial release: history through `{current_tag}`."
    else:
        previous_commit = git(
            "rev-parse", "--verify", f"refs/tags/{previous_tag}^{{commit}}"
        )
        commit_range = f"{previous_commit}..{current_commit}"
        description = f"Changes from `{previous_tag}` to `{current_tag}`."

    print(description, flush=True)
    command = [
        "git-cliff",
        "--offline",
        "--config",
        str(cliff_config),
        "--strip",
        "all",
        # The explicit range defines one section, regardless of other release tags.
        "--tag-pattern",
        "^$",
    ]
    for path in include_paths:
        command.extend(["--include-path", path])
    command.append(commit_range)
    changelog = subprocess.run(
        command,
        cwd=REPOSITORY_ROOT,
        check=True,
        stdout=subprocess.PIPE,
        encoding="utf-8",
    ).stdout.strip()
    if not changelog:
        changelog = "No changes matched the changelog filters."
    return f"## {current_tag}\n\n{description}\n\n{changelog}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument(
        "--cliff-config",
        type=Path,
        default=RELEASE_CONFIG / "cliff.toml",
        help="git-cliff configuration for rendering each component's changes",
    )
    args = parser.parse_args()
    try:
        bundle = yaml.safe_load(args.config.read_text(encoding="utf-8"))
        schema = yaml.safe_load(
            (RELEASE_CONFIG / "bundle-config.schema.yaml").read_text(encoding="utf-8")
        )
        jsonschema.validate(instance=bundle, schema=schema)
        components: dict[str, str] = bundle["components"]
        if git("rev-parse", "--is-shallow-repository") == "true":
            raise ValueError(
                "Component changelogs require full history and tags. "
                "Check out the repository with fetch-depth: 0."
            )
        cliff_config = args.cliff_config.resolve()
        if not cliff_config.is_file():
            raise ValueError(f"git-cliff configuration not found: {cliff_config}")
        tags = git("tag", "--list").splitlines()
        # Resolve every component before generating any changelog output.
        selected_tags = {
            component: get_latest_tags(f"{component}/v", version, tags)
            for component, version in components.items()
        }
        changelogs = [
            component_changelog(
                current_tag,
                previous_tag,
                COMPONENT_PATHS[component],
                cliff_config,
            )
            for component, (current_tag, previous_tag) in selected_tags.items()
        ]
        args.output.write_text("\n\n".join(changelogs) + "\n", encoding="utf-8")
    except (
        TypeError,
        ValueError,
        KeyError,
        OSError,
        yaml.YAMLError,
        jsonschema.SchemaError,
        jsonschema.ValidationError,
        subprocess.CalledProcessError,
    ) as error:
        parser.exit(1, f"Bundle changelog generation failed: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
