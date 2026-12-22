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
make -C contracts/scheduler all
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
| `test` | `cargo test --locked --package scheduler` | Runs the Scheduler package unit tests. It does not require or invoke a Wasm build. |
| `all` | `build test` | Preserves the aggregate behavior: builds the exact Scheduler Wasm artifact, then runs the Scheduler package tests. |
| `fmt` | `cargo fmt --all -- --check` | Checks formatting without modifying files. |
| `clippy` | `cargo clippy --locked --package scheduler --all-targets -- -D warnings` | Runs Clippy and treats warnings as errors. |
| `build` | `$(STELLAR) contract build --package scheduler --locked` (defaults to `stellar`) | Builds the Scheduler contract, then checks that the exact Wasm artifact exists and is non-empty. |
| `clean` | `cargo clean` | Removes generated Cargo build output from the workspace target directory. |

The `all` target preserves the aggregate workflow and depends on `build test`, in that order. It runs the exact Scheduler Wasm build and then the package tests. The standalone `test` target remains independent and does not invoke the Wasm build. The default target is `build`.

## Build output validation

The `build` target validates only:

```text
$(PROJECT_ROOT)/target/wasm32v1-none/release/scheduler.wasm
```

It does not use a wildcard such as `*.wasm`, because a wildcard could match a stale or unrelated contract artifact.

## CI relationship

The GitHub Actions workflow at `.github/workflows/soroban-ci.yml` triggers on pushes to `main` and pull requests targeting `main`. Pull-request path filters include the workflow, Cargo files, contract source, README, and `docs/**` so documentation-only changes also receive CI checks. The workflow invokes the Makefile `fmt`, `test`, `clippy`, and `build` targets. CI supplies the pinned Stellar CLI container through the Makefile `STELLAR` override.

After the Wasm build, CI records Rust/Cargo versions, the resolved locked Soroban SDK version, Stellar CLI version, source commit SHA, and `Cargo.lock` Git blob SHA. It computes SHA-256 directly from `scheduler.wasm`, writes `scheduler-build-manifest.txt`, adds the values to the GitHub Actions step summary, and uploads the Wasm binary and manifest together. The manifest's Wasm SHA-256 is not the digest of the Actions ZIP file.

The workflow currently uses major-version or channel references for `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, and `actions/upload-artifact@v4`; these references are not pinned to full action commit SHAs. Treat this as a supply-chain pinning risk until official immutable action commit SHAs are independently verified and adopted.

## Verification status

This document defines the intended commands and expected paths. A command is considered verified only when it has been executed successfully in a local worktree or an appropriate CI job. Remote GitHub tree inspection alone does not prove that a Makefile command ran successfully.
