# Stellar Scheduler DApp

A Rust smart-contract prototype for recording scheduled tasks on Stellar Soroban. The current scheduler implementation stores a task description, deadline, and status in Soroban persistent storage. Owner-based task ownership is an approved product requirement; its exact contract interface and storage design remain under specification review.

> **Project status:** Documentation is being restructured. The owner-based target is not implemented by the current contract. Build, test, deployment, and bootcamp-submission status have not been independently verified.

## Project Status

| Area | Status | Evidence |
| --- | --- | --- |
| Scheduler source | `IMPLEMENTED_VERIFIED` | `contracts/notes/src/lib.rs` defines `SchedulerContract` and three public functions. |
| Owner-based ownership | `OWNER_DECIDED` / `NOT_IMPLEMENTED` | Project Owner decision `OD-OWNER-001`; current `Task` has no owner field or authorization check. |
| Scheduler tests | `NOT_VERIFIED` | The placeholder file is not declared by `lib.rs`; no scheduler test function is present. |
| Build and lint | `NOT_VERIFIED` | No successful build, test, format, or Clippy result is recorded for the accepted baseline. |
| Wasm artifact | `UNVERIFIED` | Root `notes.wasm` exposes a Notes interface, not the current scheduler interface. |
| Testnet deployment | `NOT_VERIFIED` | No valid Contract ID, transaction hash, ledger reference, or on-chain Wasm hash is established. |
| Submission compliance | `OPEN` | The official bootcamp rubric has not been supplied. |

These labels describe available repository evidence. They are not a product, release, security, or submission approval.

## Problem and Objective

The project explores how a Soroban contract can record tasks with deadlines and expose task status through contract calls. The approved product direction associates each task with its creator/owner, represented by a Soroban `Address`.

The objective of the current workstream is to establish an auditable requirements and documentation baseline before any smart-contract implementation changes are considered.

## Scope and Non-Goals

**Present in the audited repository:** Rust workspace, a scheduler crate under `contracts/notes`, and a separate `hello-world` starter crate.

**Not present in the audited repository snapshot:** frontend, wallet application, off-chain reminder service, deployment configuration, dedicated integration-test directory, and GitHub Actions workflow directory.

A Soroban `Address` can represent a Stellar account or a contract account. The approved owner-based model does not by itself select an authorization matrix, public/private read policy, task-ID namespace, transfer feature, or listing mechanism.

Owner authorization does not make ledger data confidential. On-chain state must be treated as publicly observable.

## Current Contract Functions

The current implementation exposes:

- `add_schedule(env, id, description, deadline)`: rejects a deadline less than or equal to the current ledger timestamp, then stores a task with `PENDING`.
- `complete_task(env, id)`: sets `EXPIRED` only when the current ledger timestamp is greater than the deadline; otherwise sets `DONE`.
- `get_schedule(env, id)`: returns the stored task for an ID.

The current implementation does not associate tasks with an owner, call `require_auth`, reject an existing task ID, or autonomously update expired status. See [the current behavior specification](docs/05-smart-contract-specification.md) and [business rules](docs/03-business-rules.md).

## Technology Stack

| Component | Repository evidence |
| --- | --- |
| Language | Rust, edition 2021 in the contract crate manifest |
| Smart-contract framework | Stellar Soroban SDK |
| SDK requirement | Root manifest declares `soroban-sdk = "25"` |
| Locked SDK | `Cargo.lock` resolves `soroban-sdk` to `25.3.0` |
| Workspace | Cargo resolver 2; members match `contracts/*` |
| Build CLI | The crate Makefile invokes `stellar contract build`; no CLI version pin is present |

## Repository Structure

```text
.
├── Cargo.toml
├── Cargo.lock
├── README.md
├── contracts/
│   ├── hello-world/              # Starter/example crate
│   └── notes/                    # Current scheduler package
│       ├── Cargo.toml
│       ├── Makefile
│       └── src/
│           ├── lib.rs            # SchedulerContract source
│           └── test.rs           # Unwired test placeholder
└── notes.wasm                   # Legacy Notes interface; provenance unknown
```

## Prerequisites and Local Commands

Install a Rust toolchain compatible with the locked dependency set and a compatible Stellar CLI. The repository does not pin exact Rust or Stellar CLI versions.

From the repository root, the following are suggested local verification commands:

```sh
cargo check --workspace --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The scheduler Makefile defines these crate-local targets:

```sh
make -C contracts/notes build
make -C contracts/notes test
```

These commands are instructions, not successful execution evidence. See [Build and Verification](docs/08-build-and-verification.md) for the command inventory and verification status.

## Documentation

The [documentation index](docs/README.md) is the navigation entry point.

| Document | Purpose |
| --- | --- |
| [Project Overview](docs/01-project-overview.md) | Purpose, scope, actors, and constraints |
| [Requirements](docs/02-requirements.md) | Functional and non-functional requirements |
| [Business Rules](docs/03-business-rules.md) | Product behavior and unresolved policies |
| [System Architecture](docs/04-system-architecture.md) | Current and proposed architecture |
| [Smart Contract Specification](docs/05-smart-contract-specification.md) | Current interface, data model, keys, and authorization |
| [Task Lifecycle](docs/06-task-lifecycle.md) | Current transitions and proposed state machine |
| [Testing Strategy](docs/07-testing-strategy.md) | Test inventory and proposed test matrix |
| [Build and Verification](docs/08-build-and-verification.md) | Build commands and evidence status |
| [Deployment and Testnet Evidence](docs/09-deployment-and-testnet-evidence.md) | Deployment evidence register |
| [Roadmap and Scope](docs/10-roadmap-and-scope.md) | Phase gates and future scope |
| [Traceability Matrix](docs/11-traceability-matrix.md) | Requirements-to-rules-to-tests mapping |
| [Glossary](docs/12-glossary.md) | Project and Stellar terminology |
| [Decision Log](docs/decisions/decision-log.md) | Owner decisions and unresolved choices |

## Verification and Deployment Status

Program checks were not run as part of this documentation work. The Phase 00 audit recorded Rust/Cargo/Stellar CLI checks as environment-blocked. No result is upgraded to `PASS` by documentation review.

No verified deployment evidence is available in the accepted repository snapshot. No Contract ID is published here. No deployment, signing, or state-changing Testnet/Mainnet operation was performed.

## Contribution and Change Status

This repository is a prototype with a requirements/documentation draft under independent review. Smart-contract development must wait until GPT Manager has reviewed the complete specification and the Project Owner has explicitly approved it. See [Roadmap and Scope](docs/10-roadmap-and-scope.md).
