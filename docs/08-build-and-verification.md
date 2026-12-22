# Build and verification

This document describes the supported developer commands for the `scheduler` Cargo package.

## Workspace layout and artifact location

The repository root is the Cargo workspace root. Cargo places build output in the workspace-level `target/` directory, even when a command is invoked through the Scheduler package Makefile.

The expected optimized Soroban artifact is exactly:

```text
target/wasm32v1-none/release/scheduler.wasm
```

The Makefile resolves the workspace root from the location of `contracts/scheduler/Makefile`; it does not depend on the shell's current working directory.

## Prerequisites

- Rust and Cargo versions compatible with the committed Soroban SDK 25.3.0.
- `wasm32v1-none` target for a local Soroban Wasm build.
- Stellar CLI for `stellar contract build`.
- GNU Make for the package Makefile shortcuts.

Add the Wasm target when it is not already installed:

```bash
rustup target add wasm32v1-none
```

## Commands from the repository root

Run verification from the repository root:

```bash
cargo metadata --locked --no-deps --format-version 1
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
stellar contract build --package scheduler --locked
```

All dependency-resolving Cargo commands use `--locked` so they fail rather than silently changing `Cargo.lock`.

## Makefile shortcuts

The following commands are supported from the repository root:

```bash
make -C contracts/scheduler test
make -C contracts/scheduler fmt
make -C contracts/scheduler clippy
make -C contracts/scheduler build
make -C contracts/scheduler clean
```

They may also be run after changing the shell directory to `contracts/scheduler`:

```bash
cd contracts/scheduler
make test
make fmt
make clippy
make build
```

| Target | Command executed at workspace root | Expected effect |
|---|---|---|
| `test` | `cargo test --locked --package scheduler` | Runs the Scheduler package unit tests. It does not require a Wasm build first. |
| `fmt` | `cargo fmt --all -- --check` | Checks formatting without modifying files. |
| `clippy` | `cargo clippy --locked --package scheduler --all-targets -- -D warnings` | Runs Clippy and treats warnings as errors. |
| `build` | `stellar contract build --package scheduler --locked` | Builds the Scheduler contract, then checks that the exact Wasm artifact exists and is non-empty. |
| `clean` | `cargo clean` | Removes generated Cargo build output from the workspace target directory. |

The `all` target retains the existing compatibility behavior and runs `test`. The default target is `build`.

## Build output validation

The `build` target validates only:

```text
$(PROJECT_ROOT)/target/wasm32v1-none/release/scheduler.wasm
```

It does not use a wildcard such as `*.wasm`, because a wildcard could match a stale or unrelated contract artifact.

## CI relationship

The GitHub Actions workflow at `.github/workflows/soroban-ci.yml` performs workspace-level metadata, formatting, test, Clippy, and Soroban Wasm build checks. The Makefile shortcuts are developer conveniences; CI results must still be read from the workflow run for the exact commit being reviewed.

## Verification status

This document defines the intended commands and expected paths. A command is considered verified only when it has been executed successfully in a local worktree or an appropriate CI job. Remote GitHub tree inspection alone does not prove that a Makefile command ran successfully.
