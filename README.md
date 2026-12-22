# Stellar Scheduler DApp

**Deadline-aware task tracking built with Rust and Stellar Soroban.**

[![Soroban contract CI](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml/badge.svg?branch=main)](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml)

> **Implementation status:** The contract, 10 unit tests, and automated Wasm build are in place. A deployment of the current build to Stellar Testnet has not yet been verified, so no active Contract ID is published.

## Contents

- [1. Project overview](#1-project-overview)
- [2. Contract interface](#2-contract-interface)
- [3. Task lifecycle and deadline rules](#3-task-lifecycle-and-deadline-rules)
- [4. Data model](#4-data-model)
- [5. Repository structure](#5-repository-structure)
- [6. Prerequisites](#6-prerequisites)
- [7. Build and verification](#7-build-and-verification)
- [8. Unit test coverage](#8-unit-test-coverage)
- [9. Deploy to Stellar Testnet](#9-deploy-to-stellar-testnet)
- [10. Call the contract](#10-call-the-contract)
- [11. Deployment record](#11-deployment-record)
- [12. Historical screenshots](#12-historical-screenshots)
- [13. Known limitations](#13-known-limitations)
- [14. Roadmap](#14-roadmap)

## 1. Project overview

Stellar Scheduler is a Rust smart contract that stores tasks on the Stellar Soroban network. Each task has a unique numeric ID, a description, a deadline, and a status.

The contract provides three operations:

- **Create a task** with a deadline that is later than the current ledger timestamp.
- **Complete a task** and record whether it was completed on time.
- **Read a task** by its numeric ID.

The purpose of this project is to demonstrate how a smart contract can use the ledger timestamp to evaluate task deadlines and store the result on-chain.

**Important:** The contract does not run a background scheduler. A task remains `PENDING` after its deadline until someone calls `complete_task`. The contract evaluates the deadline only when that function is called.

## 2. Contract interface

The public interface is implemented in `contracts/scheduler/src/lib.rs`.

| Function | Parameters | Behavior | Validation |
|---|---|---|---|
| `add_schedule` | `id: u64`, `description: String`, `deadline: u64` | Stores a new task with `PENDING` status. | Deadline must be later than the current ledger timestamp. The ID must not already exist. |
| `complete_task` | `id: u64` | Changes a pending task to `DONE` or `EXPIRED`. | The task must exist and still be `PENDING`. |
| `get_schedule` | `id: u64` | Returns the stored task. | The task must exist. |

The current implementation uses panic messages for invalid operations:

| Condition | Current message |
|---|---|
| Deadline is not in the future | `Deadline harus di masa depan` |
| Task ID already exists | `ID tugas sudah dipakai` |
| Task does not exist during completion | `Tugas tidak ditemukan` |
| Task has already been completed | `Tugas sudah diselesaikan` |
| Task does not exist during lookup | `Jadwal tidak ditemukan` |

These are panic messages in the current source code, not a typed contract error enum.

## 3. Task lifecycle and deadline rules

The contract applies the following rules:

| Event | Result |
|---|---|
| A task is created with a future deadline | `PENDING` |
| `complete_task` is called before the deadline | `DONE` |
| `complete_task` is called exactly at the deadline | `DONE` |
| `complete_task` is called after the deadline | `EXPIRED` |
| The deadline passes but `complete_task` is not called | Remains `PENDING` |
| Completion is requested after the task is already `DONE` or `EXPIRED` | Rejected |

The expiry condition is strict: the contract stores `EXPIRED` only when the current ledger timestamp is greater than the deadline. A timestamp equal to the deadline is still considered on time.

### Lifecycle diagram

```mermaid
flowchart TD
    A[add_schedule] --> B{Deadline is in the future?}
    B -- No --> X[Reject creation]
    B -- Yes --> C[PENDING]
    C --> D{complete_task called?}
    D -- No --> C
    D -- Yes --> E{Current time > deadline?}
    E -- No --> F[DONE]
    E -- Yes --> G[EXPIRED]
    F --> H[Further completion rejected]
    G --> H
```

## 4. Data model

Each stored `Task` contains four fields:

| Field | Type | Description |
|---|---|---|
| `id` | `u64` | Unique numeric task ID within this contract instance. |
| `description` | Soroban `String` | Text describing the task. |
| `deadline` | `u64` | Deadline as a Unix timestamp in seconds. |
| `status` | Soroban `Symbol` | One of `PENDING`, `DONE`, or `EXPIRED`. |

Tasks are stored in Soroban persistent storage. The storage key combines the `TASK` symbol and the numeric task ID. IDs are global within the contract instance; they are not separated by wallet address.

## 5. Repository structure

```text
.
├── .github/
│   └── workflows/
│       └── soroban-ci.yml
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── README.md
├── contracts/
│   └── scheduler/
│       ├── Cargo.toml
│       ├── Makefile
│       └── src/
│           ├── lib.rs
│           └── test.rs
└── docs/
    └── 08-build-and-verification.md
```

The root `Cargo.toml` defines a Cargo workspace that discovers contract packages under `contracts/*`. The active contract package is named `scheduler`.

The optimized Wasm artifact is generated at:

```text
target/wasm32v1-none/release/scheduler.wasm
```

Build output is excluded from version control by `.gitignore`.

## 6. Prerequisites

Install the following tools:

- Rust toolchain and Cargo.
- The `wasm32v1-none` compilation target.
- Stellar CLI for Soroban build, deployment, and contract interaction.
- Docker if you want to reproduce the container-based Wasm build used by CI.

Add the WebAssembly target:

```bash
rustup target add wasm32v1-none
```

Check the installed versions:

```bash
rustc --version
cargo --version
stellar --version
```

This workspace uses Soroban SDK 25. The committed `Cargo.lock` records the resolved dependency versions. Use `--locked` when running verification and build commands.

## 7. Build and verification

Run these commands from the repository root:

```bash
# Validate workspace metadata
cargo metadata --locked --no-deps --format-version 1

# Check Rust formatting
cargo fmt --all -- --check

# Run all workspace tests
cargo test --locked --workspace

# Run Clippy and fail on warnings
cargo clippy --locked --workspace --all-targets -- -D warnings

# Build the optimized Soroban contract
stellar contract build --package scheduler --locked
```

### Makefile shortcuts

The Scheduler Makefile resolves the workspace root from its own location. Its commands work when invoked from the repository root or from another directory:

```bash
make -C contracts/scheduler test
make -C contracts/scheduler fmt
make -C contracts/scheduler clippy
make -C contracts/scheduler build
make -C contracts/scheduler all
```

| Target | Action |
|---|---|
| `test` | Runs the Scheduler package tests with the lockfile enforced. |
| `fmt` | Checks formatting without modifying source files. |
| `clippy` | Runs Clippy with warnings denied. |
| `build` | Builds the Scheduler Wasm and verifies the exact expected artifact exists and is non-empty. |
| `clean` | Runs `cargo clean` from the workspace root and removes generated Cargo build output. |

The exact Wasm output path is `target/wasm32v1-none/release/scheduler.wasm` relative to the repository root. The Makefile does not search for arbitrary Wasm files.

For the full command reference, see [Build and verification](docs/08-build-and-verification.md).

The aggregate `all` target preserves the original combined workflow by running `build` and `test`. The standalone `test` target remains independent and does not build Wasm. The GitHub Actions workflow at `.github/workflows/soroban-ci.yml` runs workspace metadata validation and the Makefile `fmt`, `test`, `clippy`, and `build` targets. It verifies the Wasm binary and uploads both `scheduler.wasm` and `scheduler-build-manifest.txt`. The manifest records the source commit, `Cargo.lock` blob SHA, locked Soroban SDK version, Rust/Cargo/Stellar CLI versions, builder image digest, binary size, and SHA-256 of the Wasm binary itself. The Wasm SHA-256 is distinct from the digest of the Actions ZIP archive.

[View Soroban contract CI runs](https://github.com/its-reinold/BuildonStellarBootcamp/actions/workflows/soroban-ci.yml).

## 8. Unit test coverage

The unit tests in `contracts/scheduler/src/test.rs` cover the following behavior:

| Test | Expected result |
|---|---|
| `add_stores_pending_task` | A new task is stored as `PENDING`. |
| `complete_at_deadline_is_done` | Completion at the exact deadline becomes `DONE`. |
| `complete_after_deadline_is_expired` | Completion after the deadline becomes `EXPIRED`. |
| `rejects_deadline_at_current_timestamp` | A deadline equal to the current timestamp is rejected. |
| `rejects_deadline_in_past` | A deadline earlier than the current timestamp is rejected. |
| `rejects_duplicate_id` | Reusing an existing task ID is rejected. |
| `rejects_second_completion` | Completing a task more than once is rejected. |
| `get_missing_task_panics` | Looking up an unknown task ID is rejected. |
| `task_stays_pending_after_deadline_until_completed` | Passing the deadline alone does not change the stored status. |
| `done_status_remains_done_after_deadline` | A task completed on time remains `DONE` after the ledger timestamp advances. |
| `duplicate_creation_preserves_original_task` | A rejected duplicate create leaves the original description, deadline, ID, and status unchanged. |
| `expired_task_cannot_be_completed_twice` | A task already marked `EXPIRED` remains terminal and rejects another completion. |
| `distinct_task_ids_coexist_without_overwrite` | Two IDs retain independent descriptions, deadlines, and statuses. |
| `completing_missing_task_panics` | Completing an unknown ID preserves the current `Tugas tidak ditemukan` failure behavior. |

The suite contains 14 regression and behavior tests. It includes the original 10 deadline/lifecycle cases plus four regression cases for duplicate-write preservation, terminal expiry, distinct-record isolation, and missing-task completion. CI results must be checked against the exact commit under review.

## 9. Deploy to Stellar Testnet

Deployment is a separate operation and must be performed by the repository owner.

First, build the Scheduler contract and create a funded Testnet identity:

```bash
stellar contract build --package scheduler --locked

stellar keys generate deployer --network testnet --fund
```

Deploy the generated Wasm artifact:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/scheduler.wasm \
  --source-account deployer \
  --network testnet
```

After a successful deployment, save the Contract ID returned by Stellar CLI and verify that it belongs to this Scheduler build.

Do not commit secret keys, seed phrases, or local Stellar configuration. Keep deployment credentials on the local machine.

## 10. Call the contract

After deployment, set the Contract ID returned by Stellar CLI:

```bash
export CONTRACT_ID="PASTE_THE_VERIFIED_CONTRACT_ID_HERE"
```

### Create a task

The example deadline `1893456000` corresponds to 2030-01-01 00:00:00 UTC.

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

### Complete a task

```bash
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  complete_task \
  --id 1
```

### Read a task

```bash
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  get_schedule \
  --id 1
```

The `--id` option specifies the deployed contract. The function name and its arguments are supplied after the `--` separator.

## 11. Deployment record

| Item | Status |
|---|---|
| Target network | Stellar Soroban Testnet |
| Contract package | `scheduler` |
| Wasm artifact | `scheduler.wasm` |
| Current Contract ID | **Pending redeployment** |
| Deployment transaction | Not recorded |
| Deployment verification | Pending |

A Contract ID must be added only after the current Scheduler Wasm has been deployed and the returned ID and transaction have been verified. No previous Contract ID is reused as evidence of the current build.

## 12. Historical screenshots

The following screenshots were included in an earlier version of the README. They are kept here as historical references only. Their origin and relationship to the current Scheduler build have not been verified, so they must not be treated as proof of the current Testnet deployment.

<details>
<summary>Show historical Testnet screenshots</summary>

![Historical Testnet interaction screenshot 1](https://github.com/user-attachments/assets/9cd753b0-889a-4dcc-8e55-f4cc52a47486)

![Historical Testnet interaction screenshot 2](https://github.com/user-attachments/assets/93ac59fe-5dd0-4f22-83f4-2d0ffb3d179f)

</details>

After deploying the current Scheduler build, replace these images with screenshots that show the verified Contract ID and successful calls to the Scheduler functions.

## 13. Known limitations

The current contract has the following limitations:

1. **No wallet authorization or ownership.** Any account can create, complete, or read tasks. The contract does not call `require_auth` and does not store an owner address.
2. **No persistent-storage TTL extension.** The contract does not renew the lifetime of stored entries. Long-term data availability requires a separate TTL and archival strategy.
3. **No automatic deadline processing.** A task remains `PENDING` after its deadline until `complete_task` is called.
4. **Global task IDs.** IDs are unique within the contract instance and are not scoped to wallet addresses.
5. **Panic-based validation.** Invalid operations currently use `panic!` and `expect` instead of returning a typed error.
6. **Limited task management.** Updating, deleting, transferring, or recurring tasks is not supported. Off-chain reminders and a frontend are also outside the current implementation.

These limitations describe the behavior of the committed source code. They are not features that the project claims to have completed.

## 14. Roadmap

Potential improvements for a future development phase:

1. Define an owner-based task model and explicit authorization rules.
2. Decide whether task IDs should remain global or become owner-scoped.
3. Design persistent-storage TTL renewal and archival recovery.
4. Introduce a documented error type for invalid contract operations.
5. Expand tests for authorization, storage lifecycle, and failure cases.
6. Consider off-chain reminders, recurring tasks, and a wallet-connected frontend as separate features.
