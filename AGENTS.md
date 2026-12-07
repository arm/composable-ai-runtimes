<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# AGENTS

These tool-agnostic instructions apply to any LLM working in this repository.

## Project context

`cairn` provides edge runtime services for camera discovery and streams
(PipeWire), messaging (Redis pub/sub), and perception workflows. Rust and Python
SDK packages under `lib/` expose these services to applications. Cairn targets
Arm Linux devices and is designed to work with [`topo`](https://github.com/arm/topo).

The project is in post-PoC active development. Preserve published APIs,
documented Redis channels and payloads, deployment workflows, and SDK-facing
behavior. Allow iteration where no compatibility surface has been established.

## Repository layout

- `services/media/`: Rust camera discovery, media API, and lifecycle notifications.
- `services/messaging/`: Redis configuration and Rust health API.
- `services/perception/`: Python perception workflow service.
- `lib/crates/`: Rust SDK workspace (`cairn`, `cairn-media`,
  `cairn-notification`, `cairn-perception`) and Python bindings (`cairn-py`).
- `lib/python/cairn/`: Python package and generated type stubs.
- `lib/tests/`: Python SDK tests and their generated protocol fixtures.
- `docs/spec/`: Service and messaging contracts; `docs/testing/`: test strategy
  and hardware validation; `docs/python-api/`: Python API documentation site.
- `.github/workflows/`, `.github/actions/`, and `.github/scripts/`: CI,
  publication workflows, and supporting tooling.

The root `compose.yaml` is the Topo deployment entry point for Media and
Messaging. `services/compose.yaml` combines Media, Messaging, and Perception;
each service also owns a `compose.yaml` in its directory. Check tracked files
when identifying components: local caches and build outputs can leave obsolete
directories in a checkout.

## Decision policy

Proceed with routine implementation decisions within the user's authorized
scope, including behavior changes needed to fulfill the request. Follow
established repository contracts and nearby conventions, and report material
assumptions.

Ask only when an unresolved choice materially affects compatibility, security,
production operations, or the requested outcome and cannot be resolved from
the request or repository evidence. Continue independent work while awaiting
clarification. Do not request approval again for work already authorized.

## Repository contracts and boundaries

- Protobuf files are API contracts. Do not hand-edit generated protobuf
  artifacts. Change the owning `.proto`, regenerate with the owning component's
  generation workflow, and commit generated files only where that area already
  does so.
- Documented Redis channel names and payload formats are compatibility
  surfaces.
- `services/**` owns deployed service behavior.
- For dependency-source supplement hooks and source-report ownership, follow
  the [licensing guide](docs/licensing-guide.md#service-dependency-source-supplements).
- `lib/**` owns reusable Rust and Python SDK behavior. SDK runtime code must
  not acquire service deployment responsibilities; test harnesses may provision
  services for validation.
- `README.md` files provide developer and operator guidance. Keep code comments
  sparse and accurate.

## Engineering gotchas

- Fail fast with actionable logs when a critical dependency is unavailable.
  Make degraded behavior predictable for Redis, PipeWire, and model assets.
- Do not add unobservable background loops; expose health or failure signals.
- Avoid helpers that only rename or partially hide an already clear value. Add
  helpers when they reduce real repetition, clarify ownership, or isolate
  non-obvious behavior.
- Use precise types at module, parser, and test-helper boundaries instead of
  broad `Any` or unstructured dictionaries when the shape is known.
- In handwritten Rust code, prefer explicit imports and re-exports over
  wildcard imports (`use module::*` and `pub use module::*`) so symbol origins
  remain searchable. Reserve wildcard imports for generated code or established
  preludes.
- Apply least privilege to capabilities, devices, and volumes. Never commit
  secrets or environment-specific private endpoints. Justify new privileged
  mappings in Compose comments.

## Task-specific workflows

- For dependency, build-selection, packaging, third-party asset, or publication
  changes, follow [Licensing and SBOM contributor guide](docs/licensing-guide.md).
- Update documentation and examples directly affected by an authorized change.
  Broad documentation rewrites require an explicit request.

## Writing conventions

Always use American English spelling and conventions in documentation, code
comments, user-facing copy, and agent responses.

## Validation routing

Run existing tests appropriate to the affected area. Add or modify focused
tests when needed to verify an authorized change or prevent a regression,
including for CI workflow changes. Avoid unrelated test cleanup.

Select the validation path relevant to the change; the blocks below are not one
sequential script. Run commands from the repository root unless a working
directory is given. For Python bindings changes, use the bindings path instead
of repeating the Rust SDK checks.

Full pre-push checks:

These hooks include tests and generated artifact checks, can modify files, and
require component dependencies. Inspect the relevant `prek.toml` files before
selecting this broad check. Avoid repeating component checks already covered by
a successful run against the same code.

```bash
prek validate-config
prek run --all-files --stage pre-push
```

Compose: validate every affected entry point, including service-local files.
For example:

```bash
docker compose -f services/media/compose.yaml config
```

Messaging service build and startup:

```bash
docker compose -f services/compose.yaml build messaging-service
docker compose -f services/compose.yaml up -d messaging-service
```

Messaging Rust checks are a separate path; startup is not a prerequisite:

```bash
cd services/messaging
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --no-deps
cargo test --all-targets --all-features
```

Media service build and standalone startup (the second command runs in the
foreground):

```bash
docker compose -f services/compose.yaml build media-service
docker compose -f services/media/compose.yaml up --build
```

Media Rust checks are a separate path; startup is not a prerequisite:

```bash
cd services/media
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --no-deps
cargo test --all-targets --all-features
```

Perception (choose a marker selection or the full suite):

Integration tests require GStreamer and PyGObject. End-to-end tests require the
packaged service and external dependencies. Unit tests do not require running
native services, but dependency installation can still require native libraries.

```bash
cd services/perception
uv run pytest -m unit
uv run pytest -m integration
uv run pytest -m e2e
uv run pytest
```

Rust SDK:

```bash
cd lib
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --no-deps
cargo test --workspace --all-targets
```

Python bindings package (when touching `lib/python/**` or `lib/crates/cairn-py/**`):
```bash
cd lib
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --no-deps
cargo test --workspace --all-targets
uv build --wheel
uv run --package arm-cairn python -m pytest -m "not e2e" tests
```

For Python binding API changes, also regenerate the type stubs from `lib`:

```bash
cargo run -p arm-cairn-py --bin stub_gen
```

Review and include affected `.pyi` files. Verify freshness with the
`python-stubs-current` hook in `lib/prek.toml`, which regenerates the stubs and
checks for unstaged changes to the generated stubs.

Python SDK tests require `protoc` and `redis-server`. See `lib/README.md` for
the Perception end-to-end SDK test path and its ARM64 Docker requirement.

Verify relevant observable behavior; lint and startup alone do not establish
correctness. Clean up validation resources without stopping pre-existing user
services.

State explicitly when hardware-dependent or environment-specific validation
could not run and why.

## Change and review expectations

Before editing, read the owning implementation and identify affected contracts,
runtime behavior, generated artifacts, and documentation surfaces. Make
targeted changes and follow nearby code conventions.

After a non-trivial change, review the complete changed surface:

- remove stale names, unnecessary state, duplicated logic, and misleading
  comments introduced or directly affected by the change;
- confirm setup, branches, assertions, artifacts, and side effects support the
  owning component's responsibility;
- compare nearby implementations and tests for consistent ownership and
  failure handling;
- search for obsolete commands, fields, environment variables, and
  documentation references.

Treat clear in-scope issues found during this review as part of the change
unless fixing them would materially broaden requirements. Avoid unrelated
cleanup.

For code review, report findings before summaries. Verify language best
practices, repository standards, compatibility impact, and documentation
accuracy. Update this file only when a durable repository convention,
validation entry point, path, or compatibility boundary changes.

Before completion:

- run proportionate validation, including existing tests appropriate to the affected area;
- report remaining relevant documentation and test gaps;
- summarize material runtime, compatibility, and migration impacts, residual
  risks, and validation limitations.

## Pull requests

- Follow `.github/PULL_REQUEST_TEMPLATE.md`, preserving its headings,
  checklist wording, links, and comments. Fill designated sections and change
  checkbox states truthfully; follow the template's review-readiness rules.
- Keep PRs focused and independently reviewable. Treat 500 changed lines as a
  guideline, considering generated artifacts and lockfiles separately from
  handwritten changes. Split unrelated changes, not cohesive work solely to
  meet a line count.
- Start `Background, Change and Impact` with the problem, who it affects, and
  why it matters, then explain the resulting behavior and relevant tradeoffs.
  Use evidence from the task, ticket, or code; ask if essential motivation is
  missing rather than inventing it. Write for a reviewer without chat context.
- Describe changes in declarative present tense, such as "The scanner excludes
  generated files." Use past tense for historical facts and imperative wording
  for validation steps when appropriate.
- Use a conventional-commit title (`docs:`, `test:`, `fix:`, `feat:`, or
  `chore:`) with a lowercase subject.
