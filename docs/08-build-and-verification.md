# Build and Verification

**Status:** Repository commands are `SOURCE_VERIFIED`; build/test execution remains `NOT_VERIFIED`.

## 1. Workspace and Package Layout

- Root `Cargo.toml`: Cargo workspace, resolver 2, members `contracts/*`.
- Scheduler package: `contracts/notes`, package name `notes`, edition 2021.
- Starter crate: `contracts/hello-world`.
- Both crates declare `lib` and `cdylib` crate types.

## 2. Dependency and Toolchain Constraints

| Item | Observed value |
| --- | --- |
| Root SDK requirement | `soroban-sdk = "25"` |
| Locked SDK | `25.3.0` |
| Crate edition | `2021` |
| Rust toolchain file | Not present in audited tree |
| Exact Rust version pin | Not documented in repository |
| Exact Stellar CLI version pin | Not documented in repository |
| Lockfile | Present |

The manifest requirement is a compatible version range; the lockfile records the exact resolved package version. Do not describe the root manifest as pinning exactly 25.3.0.

## 3. Repository-Defined Make Targets

The `contracts/notes/Makefile` defines:

| Command | Defined behavior |
| --- | --- |
| `make -C contracts/notes build` | Runs `stellar contract build`, then lists matching Wasm files under `target/wasm32v1-none/release/` relative to the crate working directory |
| `make -C contracts/notes test` | Depends on `build`, then runs `cargo test` |
| `make -C contracts/notes fmt` | Runs `cargo fmt --all`; may modify Rust files |
| `make -C contracts/notes clean` | Runs `cargo clean` |

These are source-defined targets. They have not been executed as part of this documentation task.

## 4. Suggested Read-Only Verification Commands

From repository root:

```sh
cargo check --workspace --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

For scheduler Wasm build, use the repository-defined `make -C contracts/notes build` only after a future implementation task authorizes build verification. A build command is not a deployment.

## 5. Expected Artifacts and Provenance

A successful Soroban build should produce a Wasm artifact under the CLI/build output path. Record:

- source commit SHA;
- exact manifest and lockfile blob identities;
- Rust version and target;
- Stellar CLI version;
- SDK version;
- build command and exit code;
- Wasm SHA-256 or Git blob identity;
- any contract-spec/interface inspection output.

Do not identify a binary as a scheduler build unless its interface and source provenance match.

## 6. Existing Wasm Mismatch

The tracked root `notes.wasm` contains a Notes interface (`create_note`, `delete_note`, `get_notes`, `Note`) and does not match current source (`SchedulerContract`, `add_schedule`, `complete_task`, `get_schedule`). Its provenance is unknown. It remains untouched and must not be described as a verified scheduler artifact.

## 7. Verification Checklist

| Check | Current result | Evidence |
| --- | --- | --- |
| Repository baseline | `PASS` | GitHub refs/tree re-fetched for the documentation task |
| Source review | `PASS` | Scheduler source, test placeholder, manifests and lockfile fetched |
| `cargo check` | `NOT_RUN` | Program checks are outside this documentation task |
| `cargo test` | `NOT_RUN` | No tests added or executed |
| `cargo fmt --check` | `NOT_RUN` | No source formatting operation performed |
| Clippy | `NOT_RUN` | Not in scope |
| Soroban Wasm build | `NOT_RUN` | Not in scope |
| Documentation checks | See Phase 02 execution report | Markdown, link and diff checks only |

## 8. SDK 25.3.0 Source Compatibility References

The following links point to the SDK tag that matches `Cargo.lock`, rather than current `latest` examples:

- [Address API — v25.3.0](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/address.rs): includes `require_auth` and `require_auth_for_args`.
- [Storage API — v25.3.0](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/storage.rs): includes persistent key-specific `extend_ttl`.
- [Environment/test utilities — v25.3.0](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/env.rs): includes `mock_auths`, `mock_all_auths`, and `auths`.

Current Stellar documentation may contain Protocol 30 / SDK 30 examples. Those examples are useful for concepts, but exact code must be cross-checked against v25.3.0 before compilation.
