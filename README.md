# Stellar Scheduler DApp

Stellar Scheduler DApp is a Rust smart contract for creating tasks with Unix-timestamp deadlines and recording whether a task was completed on time (`DONE`) or after its deadline (`EXPIRED`) on the Stellar Soroban platform. The current contract exposes three entry points—`add_schedule`, `complete_task`, and `get_schedule`—and stores task records in Soroban persistent storage. This repository contains the contract source and local tests; a current Testnet deployment has not yet been verified.

## Features

| Function | Parameters | Behavior | Errors |
|---|---|---|---|
| `add_schedule` | `id: u64`, `description: String`, `deadline: u64` | Creates a task with `PENDING` status. The deadline must be strictly later than the current ledger timestamp. | Panics if the deadline is not in the future or the task ID has already been used. |
| `complete_task` | `id: u64` | Completes a task that is still `PENDING`. It records `DONE` when the current ledger timestamp is less than or equal to the deadline; otherwise it records `EXPIRED`. | Panics if the task does not exist or is no longer `PENDING`. |
| `get_schedule` | `id: u64` | Returns the stored task, including its ID, description, deadline, and status. | Panics if the task does not exist. |

### Task data

Each task stores:

- `id`: numeric task identifier.
- `description`: task description.
- `deadline`: Unix timestamp in seconds.
- `status`: `PENDING`, `DONE`, or `EXPIRED`.

A task remains `PENDING` after its deadline until `complete_task` is called. The contract does not run a background scheduler or update task states automatically.

## Project Structure

```text
.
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

The workspace discovers contract crates under `contracts/*`. The active package is named `scheduler`, so the expected optimized Wasm artifact is `target/wasm32v1-none/release/scheduler.wasm`.

## Prerequisites

Install the following tools before building:

- Rust toolchain with Cargo.
- The WebAssembly target `wasm32v1-none`.
- Stellar CLI.

Add the target with:

```bash
rustup target add wasm32v1-none
```

Check the installed tool versions:

```bash
rustc --version
cargo --version
stellar --version
```

The workspace uses Soroban SDK 25. The committed lockfile pins the resolved dependency versions for reproducible Cargo builds.

## Build and Test

Run these commands from the repository root:

```bash
# Validate workspace metadata
cargo metadata --no-deps --format-version 1

# Check Rust formatting
cargo fmt --all -- --check

# Run the contract unit tests
cargo test

# Run Clippy and treat warnings as errors
cargo clippy --all-targets -- -D warnings

# Build the optimized Soroban Wasm artifact
stellar contract build
```

The compiled contract should be available at:

```text
target/wasm32v1-none/release/scheduler.wasm
```

The Makefile in `contracts/scheduler` also provides `build`, `test`, `fmt`, and `clean` targets.

## Deploy to Testnet

Deployment is an owner-operated step. It creates or uses a funded Testnet identity and submits the compiled Scheduler contract:

```bash
# Add the Wasm target if it is not installed
rustup target add wasm32v1-none

# Build the Scheduler contract
stellar contract build

# Generate and fund a Testnet identity
stellar keys generate deployer --network testnet --fund

# Deploy the contract and record the Contract ID returned by the CLI
stellar contract deploy \
  --wasm target/wasm32v1-none/release/scheduler.wasm \
  --source-account deployer \
  --network testnet
```

Keep the generated identity local. Do not commit secret keys, seed phrases, or local Stellar configuration to this repository.

## Interact

After deployment, set `CONTRACT_ID` in your shell to the actual Contract ID returned by Stellar CLI. Then invoke the contract functions:

```bash
# Create a task. The example deadline is 2030-01-01 00:00:00 UTC.
stellar contract invoke \
  --contract-id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  add_schedule \
  --id 1 \
  --description "Finish the project assignment" \
  --deadline 1893456000

# Complete the task and let the contract compare the ledger timestamp
stellar contract invoke \
  --contract-id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  complete_task \
  --id 1

# Read the task
stellar contract invoke \
  --contract-id "$CONTRACT_ID" \
  --source-account deployer \
  --network testnet \
  -- \
  get_schedule \
  --id 1
```

The `--` separator marks the beginning of the contract function and its arguments. Use a real Contract ID and a funded Testnet identity when running these commands.

## Deployed Contract

| Field | Value |
|---|---|
| Network | Stellar Soroban Testnet |
| Contract ID | **TBD (redeploy required)** |

The previously listed Contract ID is intentionally not retained. A new deployment must be performed from the Scheduler Wasm artifact, and its returned Contract ID must be checked before this section is updated.

## Testnet Screenshots

The existing image links are retained from the earlier README. Their contents and relationship to the current Scheduler contract have not been independently verified. Replace or reconfirm them after deploying the current Scheduler build.

![Existing Testnet screenshot 1](https://github.com/user-attachments/assets/9cd753b0-889a-4dcc-8e55-f4cc52a47486)

![Existing Testnet screenshot 2](https://github.com/user-attachments/assets/93ac59fe-5dd0-4f22-83f4-2d0ffb3d179f)

## Known Limitations

- **No authorization or ownership checks:** any account may create a task, complete a task, or read a task by ID. The contract does not associate tasks with wallet addresses.
- **Persistent-storage TTL is not extended:** the current implementation does not renew the lifetime of stored task entries. Data availability is therefore subject to Soroban storage archival and restoration rules.
- **No automatic expiry:** a task remains `PENDING` after its deadline until someone calls `complete_task`.
- **Global task IDs:** task IDs are not scoped by owner, and duplicate IDs are rejected rather than namespaced.
- **Limited lifecycle operations:** the contract currently has no task update, delete, transfer, or recurring-task function.

These are documented limitations of the current implementation, not features that this repository claims to provide.

## Roadmap

Potential follow-up work, subject to separate design and implementation review:

1. Add wallet-based task ownership and an explicit authorization policy.
2. Decide whether task IDs should be global or owner-scoped.
3. Define a persistent-storage TTL renewal and archival recovery strategy.
4. Expand contract tests, including authorization, storage, and edge-case coverage.
5. Consider off-chain reminders, recurring schedules, and a wallet-connected frontend as separate extensions.
