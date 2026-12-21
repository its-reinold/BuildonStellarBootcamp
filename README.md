# Stellar Scheduler DApp

## Project Overview

Stellar Scheduler DApp is a Soroban smart-contract prototype for recording tasks with deadlines and retrieving their stored status. The scheduler contract is implemented in Rust in `contracts/notes/src/lib.rs` and uses the Stellar Soroban SDK.

The current repository contains smart-contract crates only. It does not contain a frontend, wallet integration, or off-chain reminder service.

## Current Project Status

| Area | Current status |
| --- | --- |
| Scheduler contract source | Present in `contracts/notes/src/lib.rs`. The source defines task creation, status updates, and task retrieval. |
| Scheduler regression tests | Not implemented. The existing test placeholder is not declared as a module from `lib.rs`. |
| Build and test execution | Not verified in the Phase 00 audit. The required Rust and Stellar toolchain was unavailable in that environment. |
| Testnet deployment | Not independently verified. No valid contract ID or deployment evidence is established by the audited repository snapshot. |
| Wasm artifact | The tracked root-level `notes.wasm` exposes a Notes interface and does not match the current scheduler source interface. Its provenance is unknown. |
| Submission compliance | Not assessed. The official bootcamp rubric was not available for review. |

This status describes the audited repository snapshot. It is not a release or submission approval.

## Repository Structure

```text
.
├── Cargo.toml
├── Cargo.lock
├── README.md
├── contracts/
│   ├── hello-world/
│   │   ├── Cargo.toml
│   │   ├── Makefile
│   │   └── src/
│   │       ├── lib.rs
│   │       └── test.rs
│   └── notes/
│       ├── Cargo.toml
│       ├── Makefile
│       └── src/
│           ├── lib.rs
│           └── test.rs
└── notes.wasm
```

The root Cargo workspace includes all directories matching `contracts/*`. The scheduler source is in the `notes` package; the package and directory have not been renamed. The `hello-world` crate is a starter example and is not the scheduler contract.

The audited tree does not contain a frontend directory, a `docs` directory, scripts, a deployment-configuration directory, a dedicated integration-test directory, or a `.github/workflows` directory.

## Smart Contract Architecture

The scheduler contract is defined as `SchedulerContract` in `contracts/notes/src/lib.rs`.

Its `Task` data type contains:

| Field | Rust type | Meaning |
| --- | --- | --- |
| `id` | `u64` | Task identifier |
| `description` | `String` | Task description |
| `deadline` | `u64` | Deadline represented as a Unix timestamp |
| `status` | `Symbol` | Current status symbol, such as `PENDING`, `DONE`, or `EXPIRED` |

Tasks are stored in Soroban persistent storage under a key composed of the `TASK` symbol and the task ID.

The root workspace uses Cargo resolver version 2 and includes `contracts/*`. The workspace manifest specifies `soroban-sdk = "25"`; the lockfile resolves `soroban-sdk` to version `25.3.0`.

## Public Contract Functions

### `add_schedule(env, id, description, deadline)`

Creates a task and stores it with status `PENDING`.

The function rejects a deadline that is less than or equal to the current ledger timestamp. The inspected implementation does not check whether the task ID is already in use. Reusing an ID therefore overwrites the task stored under that key. This is observed source behavior, not an approved duplicate-ID policy.

### `complete_task(env, id)`

Loads the task and updates its status using the current ledger timestamp:

- If the current ledger timestamp is greater than the deadline, the status becomes `EXPIRED`.
- If the timestamp is equal to or less than the deadline, the status becomes `DONE`.

The function recalculates the status on every invocation. A task previously marked `DONE` can therefore become `EXPIRED` if the function is called again after its deadline.

Expiration is not updated autonomously by the inspected contract. A status change occurs when `complete_task` is invoked.

### `get_schedule(env, id)`

Returns the stored `Task` for the specified ID. The current implementation uses `expect` when reading storage, so a missing task causes a contract error rather than returning an optional value.

## Observed Current Behavior and Known Limitations

The following points describe the inspected source. They are not product decisions or assurances that the behavior is acceptable:

- **Duplicate IDs:** An existing task ID is not rejected; writing another task with that ID replaces the stored value.
- **Deadline boundary:** A deadline must be strictly later than the current ledger timestamp when a task is created. Completion at exactly the deadline is classified as `DONE`.
- **Repeated completion:** Each call recalculates the status. `DONE` is not enforced as a terminal state by the current implementation.
- **Authorization:** The inspected scheduler source contains no task-owner field, owner argument, or `require_auth` call. An owner-scoped access model is not implemented in this source.
- **Expiration trigger:** The contract does not update expired status in the background. The status is evaluated when `complete_task` is called.
- **Missing tasks:** `complete_task` and `get_schedule` use `expect` when the requested storage entry is absent.
- **Description validation:** No explicit empty-description or maximum-length validation is present in the inspected source.
- **Storage retention:** Tasks use persistent storage. The source does not call `persistent().extend_ttl`, and the repository does not document a retention or restoration procedure. Indefinite availability is not established.

The intended policies for duplicate IDs, authorization, deadline equality, repeated completion, expiration, description limits, and retention remain subject to Project Owner decisions.

## Prerequisites and Build Commands

The repository uses Rust and Cargo with the Soroban SDK. The contract Makefiles also invoke the Stellar CLI through `stellar contract build`.

The repository does not pin a Rust toolchain or a Stellar CLI version. Use compatible versions for the SDK and Soroban environment when performing local verification.

From the scheduler crate directory (`contracts/notes`), the Makefile defines these targets:

| Command | Defined behavior |
| --- | --- |
| `make build` | Runs `stellar contract build` and lists matching Wasm files under the target directory. |
| `make test` | Runs the build target first, then `cargo test`. |
| `make fmt` | Runs `cargo fmt --all` and may modify Rust source formatting. |
| `make clean` | Runs `cargo clean`. |

Example local verification commands from the repository root:

```sh
cargo test --workspace --locked
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

These are commands to run in a compatible local environment, not recorded successful results. The Phase 00 audit did not execute them because the required toolchain was unavailable.

## Testing Status

The file `contracts/notes/src/test.rs` contains no scheduler test functions. The scheduler source file `contracts/notes/src/lib.rs` does not declare `mod test`, so the placeholder test file is not wired into the crate's test module.

No scheduler test coverage or passing scheduler test result is established by the audited snapshot. The `hello-world` starter crate has a separate example test; that test does not verify scheduler behavior.

A future regression suite should be planned after the Project Owner confirms the scheduler's product rules. Candidate cases include task creation, invalid deadlines, duplicate IDs, retrieval of known and unknown IDs, completion before/at/after the deadline, repeated completion, authorization expectations, and storage lifecycle behavior. No such tests are added or claimed here.

## Wasm Artifact Status

The root-level `notes.wasm` file is 2,546 bytes in the audited repository snapshot. Its embedded interface identifies the older Notes contract functions `create_note`, `delete_note`, and `get_notes`, and the `Note` type.

That interface does not match the current Rust scheduler source, which defines `SchedulerContract`, `Task`, `add_schedule`, `complete_task`, and `get_schedule`. The artifact's source provenance and reproducible build relationship are not established. It is therefore not identified here as a current scheduler release artifact.

The binary is retained unchanged in the repository. No Wasm rebuild or replacement was performed as part of this documentation update.

## Testnet and Deployment Evidence

The audited repository snapshot does not establish a valid deployed scheduler Contract ID, deployment transaction, ledger reference, on-chain Wasm hash, or independently verified Testnet interaction.

The previously listed Contract ID and placeholder have been removed because the address string did not satisfy the expected StrKey length format and no verified replacement was available. No replacement address is inferred or supplied.

The following are external GitHub user-attachment references that appeared in the previous README. Their contents and their relationship to the current `SchedulerContract` have not been independently verified. They must not be treated as proof of deployment or successful interaction:

- [External screenshot reference 1](https://github.com/user-attachments/assets/9cd753b0-889a-4dcc-8e55-f4cc52a47486)
- [External screenshot reference 2](https://github.com/user-attachments/assets/93ac59fe-5dd0-4f22-83f4-2d0ffb3d179f)

Deployment status remains unverified. No deployment, transaction signing, or Testnet/Mainnet state change was performed.

## Roadmap

The following work is not implemented by this documentation change. It requires further evidence, product decisions, and separate authorization:

1. Confirm the product model: global permissionless tasks or wallet/owner-scoped tasks.
2. Decide duplicate-ID handling, deadline-equality semantics, repeated-completion policy, and whether expiration requires an external automation mechanism.
3. Define description validation and storage-retention expectations.
4. Establish reproducible Rust/Soroban build and scheduler regression-test procedures.
5. Reconcile the tracked `notes.wasm` artifact with the scheduler source through a separately approved provenance and build task.
6. Verify any intended Testnet deployment using a canonical Contract ID and public deployment evidence.
7. Confirm the official bootcamp rubric before making any submission-compliance statement.
8. Consider frontend, wallet, and off-chain components only if the Project Owner confirms that they are within product scope.

This README documents the inspected repository state. It does not imply that the project is deployed, production-ready, or ready for submission.
