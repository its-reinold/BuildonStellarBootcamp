# Stellar Scheduler DApp

[![Soroban contract CI](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml/badge.svg?branch=rapikan-repo)](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml)

A Rust smart contract built with Stellar Soroban for creating tasks with deadlines and recording completion outcomes on-chain. Each task stores an ID, description, Unix timestamp deadline, and lifecycle status. The contract exposes three operations: create a task, complete a pending task, and read a task by ID.

> **Project status:** contract source, unit tests, and CI build are implemented. A current Testnet deployment has **not** been verified. The Contract ID is therefore intentionally marked as pending redeployment.

## Contents

- [1. Project overview](#1-project-overview)
- [2. Features and contract interface](#2-features-and-contract-interface)
- [3. Task lifecycle and business rules](#3-task-lifecycle-and-business-rules)
- [4. Data model](#4-data-model)
- [5. Project structure](#5-project-structure)
- [6. Requirements](#6-requirements)
- [7. Build, test, and verify](#7-build-test-and-verify)
- [8. Test coverage](#8-test-coverage)
- [9. Deploy to Stellar Testnet](#9-deploy-to-stellar-testnet)
- [10. Invoke the contract](#10-invoke-the-contract)
- [11. Deployment record](#11-deployment-record)
- [12. Historical screenshots](#12-historical-screenshots)
- [13. Known limitations](#13-known-limitations)
- [14. Roadmap](#14-roadmap)

## 1. Project overview

Stellar Scheduler demonstrates how a Soroban smart contract can store task data and evaluate a task's completion time against the ledger timestamp.

The contract does **not** run a background scheduler. A task remains `PENDING` until a caller invokes `complete_task`. At that point, the contract compares the current ledger timestamp with the task deadline and stores the final result.

### Scope

**Implemented**

- Create a task with a unique numeric ID.
- Reject a deadline that is not strictly in the future at creation time.
- Store the initial status as `PENDING`.
- Mark a pending task as `DONE` when completed at or before its deadline.
- Mark a pending task as `EXPIRED` when completed after its deadline.
- Reject attempts to complete a task that is already in a terminal state.
- Read a task by ID.

**Not implemented**

- Wallet-based task ownership or authorization.
- Automatic/background deadline processing.
- Task editing, deletion, transfer, reminders, or recurring schedules.
- A frontend application.

## 2. Features and contract interface

The public contract interface is defined in `contracts/scheduler/src/lib.rs`.

| Function | Parameters | Result | Validation and errors |
|---|---|---|---|
| `add_schedule` | `id: u64`, `description: String`, `deadline: u64` | Stores a new task with `PENDING` status. | Deadline must be greater than the current ledger timestamp. ID must not already exist. Panics with `Deadline harus di masa depan` or `ID tugas sudah dipakai`. |
| `complete_task` | `id: u64` | Stores `DONE` or `EXPIRED` for a pending task. | Task must exist and still be `PENDING`. Panics with `Tugas tidak ditemukan` or `Tugas sudah diselesaikan`. |
| `get_schedule` | `id: u64` | Returns the stored `Task`. | Task must exist. Panics with `Jadwal tidak ditemukan`. |

The current function signatures are intentionally kept small and unchanged. The errors above describe the panic messages in the current source code; they are not a custom, typed contract error enum.

## 3. Task lifecycle and business rules

### Deadline rules

| Condition | Stored status |
|---|---|
| Task is created with a future deadline | `PENDING` |
| `complete_task` is called at or before the deadline | `DONE` |
| `complete_task` is called after the deadline | `EXPIRED` |
| Deadline passes but nobody calls `complete_task` | Remains `PENDING` |
| `complete_task` is called after status becomes `DONE` or `EXPIRED` | Rejected |

The comparison is strict on expiry: `current_timestamp > deadline` produces `EXPIRED`. Equality with the deadline is still `DONE`.

### Lifecycle diagram

```mermaid
flowchart TD
    A[add_schedule] --> B{Deadline > ledger timestamp?}
    B -- No --> X[Reject creation]
    B -- Yes --> C[PENDING]
    C --> D{complete_task called?}
    D -- No --> C
    D -- Yes --> E{Ledger timestamp > deadline?}
    E -- No --> F[DONE]
    E -- Yes --> G[EXPIRED]
    F --> H[Further completion rejected]
    G --> H
```

A task is not automatically marked expired when time passes. The transition from `PENDING` to `EXPIRED` happens only when `complete_task` is invoked after the deadline.

## 4. Data model

The `Task` contract type contains four fields:

| Field | Type | Meaning |
|---|---|---|
| `id` | `u64` | Numeric task identifier. |
| `description` | Soroban `String` | Human-readable task description. |
| `deadline` | `u64` | Unix timestamp in seconds. |
| `status` | Soroban `Symbol` | `PENDING`, `DONE`, or `EXPIRED`. |

Tasks are stored in Soroban persistent storage under a key composed of the `TASK` symbol and the numeric task ID. IDs are global within this contract instance; they are not scoped by wallet address.

## 5. Project structure

```text
.
├── .github/
│   └── workflows/
│       └── soroban-ci.yml
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── README.md
└── contracts/
    └── scheduler/
        ├── Cargo.toml
        ├── Makefile
        └── src/
            ├── lib.rs
            └── test.rs
```

The root `Cargo.toml` defines a Cargo workspace that discovers contract crates under `contracts/*`. The active contract package is named `scheduler`.

The optimized contract artifact is expected at:

```text
target/wasm32v1-none/release/scheduler.wasm
```

Generated build output is excluded from Git by `.gitignore`.

## 6. Requirements

Install:

- Rust toolchain and Cargo.
- The `wasm32v1-none` Rust target.
- Stellar CLI for Soroban build and deployment.
- Docker only if you want to reproduce the container-based build used by CI.

Add the WebAssembly target:

```bash
rustup target add wasm32v1-none
```

Check installed tools:

```bash
rustc --version
cargo --version
stellar --version
```

The workspace uses Soroban SDK 25. The committed `Cargo.lock` records the resolved dependency versions; use `--locked` for verification and build commands.

## 7. Build, test, and verify

Run from the repository root:

```bash
# Validate workspace metadata without changing the lockfile
cargo metadata --locked --no-deps --format-version 1

# Check formatting
cargo fmt --all -- --check

# Run all workspace tests
cargo test --locked --workspace

# Run Clippy and fail on warnings
cargo clippy --locked --workspace --all-targets -- -D warnings

# Build the optimized Soroban Wasm artifact
stellar contract build --package scheduler --locked
```

### CI verification

The workflow at `.github/workflows/soroban-ci.yml` runs the same metadata, formatting, test, and Clippy checks, then builds the Soroban Wasm artifact in the official Stellar CLI container. It verifies the Wasm file exists and begins with the WebAssembly magic bytes before uploading the artifact.

Open [the repository's CI runs](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml) to inspect the latest result. The badge at the top of this README tracks the `rapikan-repo` branch; it does not claim that a Testnet deployment exists.

## 8. Test coverage

The current unit tests in `contracts/scheduler/src/test.rs` cover:

| Test | Expected behavior |
|---|---|
| `add_stores_pending_task` | A new task is stored as `PENDING`. |
| `complete_at_deadline_is_done` | Completion at the exact deadline becomes `DONE`. |
| `complete_after_deadline_is_expired` | Completion after the deadline becomes `EXPIRED`. |
| `rejects_deadline_at_current_timestamp` | A deadline equal to the current ledger timestamp is rejected. |
| `rejects_deadline_in_past` | A deadline earlier than the current ledger timestamp is rejected. |
| `rejects_duplicate_id` | Reusing a task ID is rejected. |
| `rejects_second_completion` | Completing an already completed task is rejected. |
| `get_missing_task_panics` | Reading an unknown ID is rejected. |
| `task_stays_pending_after_deadline_until_completed` | Passing the deadline alone does not mutate the stored status. |
| `done_status_remains_done_after_deadline` | A task completed on time remains `DONE` when the ledger timestamp later advances. |

The list describes the committed test suite. See the CI run linked above for the executed result associated with a specific commit.

## 9. Deploy to Stellar Testnet

Deployment is a separate, owner-operated step. Build first, then generate and fund a Testnet identity:

```bash
stellar contract build --package scheduler --locked

stellar keys generate deployer --network testnet --fund
```

Deploy the artifact produced by the build:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/scheduler.wasm \
  --source-account deployer \
  --network testnet
```

Record the Contract ID printed by the successful deployment. Do not copy an ID from an earlier deployment unless it has been verified to refer to this Scheduler Wasm build.

Keep secret keys, seed phrases, and local Stellar configuration out of the repository. The `.gitignore` excludes `.env` and `.stellar/`, but secrets must still be handled carefully.

## 10. Invoke the contract

After deployment, set the actual Contract ID returned by Stellar CLI in your shell:

```bash
export CONTRACT_ID="PASTE_THE_VERIFIED_CONTRACT_ID_HERE"
```

Create a task. The example deadline `1893456000` is 2030-01-01 00:00:00 UTC:

```bash
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  add_schedule \
  --id 1 \
  --description "Finish the project assignment" \
  --deadline 1893456000
```

Complete the task:

```bash
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  complete_task \
  --id 1
```

Read the task:

```bash
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  get_schedule \
  --id 1
```

The `--id` option identifies the deployed contract. Arguments after the `--` separator are passed to the selected contract function.

## 11. Deployment record

| Field | Current value |
|---|---|
| Network intended for deployment | Stellar Soroban Testnet |
| Contract package | `scheduler` |
| Wasm artifact | `scheduler.wasm` |
| Contract ID | **TBD — redeployment required** |
| Deployment transaction | Not recorded |
| Deployment verification | Pending |

No current Testnet Contract ID or successful deployment transaction is claimed in this repository. This section must be updated only after deploying the Scheduler Wasm and independently checking the returned Contract ID and transaction.

## 12. Historical screenshots

The following image links were present in the earlier README and are retained for reference. Their provenance and whether they show the current Scheduler contract have not been independently verified. They are **not** presented as proof of the current deployment.

<details>
<summary>Show historical Testnet screenshots</summary>

![Historical Testnet interaction screenshot 1](https://github.com/user-attachments/assets/9cd753b0-889a-4dcc-8e55-f4cc52a47486)

![Historical Testnet interaction screenshot 2](https://github.com/user-attachments/assets/93ac59fe-5dd0-4f22-83f4-2d0ffb3d179f)

</details>

After a new Scheduler deployment, replace these references with screenshots showing the actual new Contract ID and successful Scheduler function calls.

## 13. Known limitations

1. **No authorization or ownership:** anyone who can invoke the contract can create tasks, complete tasks, and read task data by ID. The contract does not call `require_auth` and stores no owner address.
2. **No storage TTL renewal:** the contract writes to persistent storage but does not extend entry TTL. Long-term availability therefore requires a separately designed TTL and archival strategy.
3. **No automatic expiry:** tasks remain `PENDING` after their deadline until `complete_task` is called.
4. **Global task IDs:** IDs are unique only within this contract instance and are not namespaced by wallet address.
5. **Panic-based error handling:** current entry points use `panic!` and `expect` for invalid conditions rather than returning a typed error enum.
6. **Limited task management:** update, delete, transfer, recurring schedules, reminders, and frontend functionality are not implemented.

These limitations are explicit properties of the current code. The README does not claim that they have already been solved.

## 14. Roadmap

Possible follow-up work, subject to a separate design review and implementation approval:

1. Specify an owner-based data model and explicit authorization rules.
2. Decide whether IDs should remain global or become owner-scoped.
3. Design persistent-storage TTL renewal and archival recovery.
4. Replace panic-only error handling with a documented error model without breaking the intended interface.
5. Extend unit and integration tests for authorization, storage lifecycle, and failure paths.
6. Consider off-chain reminders, recurring tasks, and a wallet-connected frontend as separate extensions.
