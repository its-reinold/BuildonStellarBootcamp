# Project Overview

**Status:** `DRAFT`  
**Evidence basis:** Repository source at Phase 01 commit `5b3bed1247844ea79227089c73b313e0a202a132`, plus Owner decision `OD-OWNER-001`.

## 1. Background and Problem Statement

The project explores a decentralized record of tasks that include a description and a deadline. The current smart-contract prototype stores task data and exposes functions to create a task, update a status, and retrieve a task.

The current code is a small prototype. The repository does not establish a complete user application, deployed product, or verified bootcamp submission. Any broader problem statement or user benefit should be confirmed against the eventual product scope.

## 2. Project Vision and Objectives

**Vision (proposed):** provide an owner-associated, on-chain task record whose status can be evaluated against a ledger timestamp.

Objectives for the requirements workstream:

1. Associate each task with its creator/owner represented by a Soroban `Address` (`OWNER_DECIDED`).
2. Specify how an owner authorizes task creation and any owner-controlled mutations.
3. Specify identity, storage, indexing, and lifecycle rules before implementation.
4. Provide acceptance criteria and a regression-test strategy that can be reviewed independently.
5. Keep build, Wasm, and Testnet evidence distinct from documentation claims.

These objectives do not imply that the target behavior has been implemented.

## 3. Target Users and Actors

| Actor | Status | Description |
| --- | --- | --- |
| Task owner | `OWNER_DECIDED` concept | Creator/owner represented by a Soroban `Address`. This address may be a Stellar account or a contract account. |
| Contract caller | `SOURCE_OBSERVED` | The caller of a public contract function. Current source does not explicitly identify or authorize a task owner. |
| Wallet or client application | `PROPOSED` | A client that collects the required Soroban authorization and invokes the contract. No client exists in the repository. |
| Public observer | `SOURCE/NETWORK CONTEXT` | A party able to inspect public ledger state through network tooling; contract-method read checks do not create data confidentiality. |
| Keeper/expiration caller | `OPEN` | A possible actor to trigger an expiration transition if the Owner selects permissionless or externally triggered expiry. |

## 4. Scope

### Current repository scope

- Cargo workspace using Rust and Soroban SDK.
- Scheduler package located at `contracts/notes`.
- Public contract type `SchedulerContract`.
- Task fields `id`, `description`, `deadline`, and `status`.
- Persistent storage for task records.
- Separate `hello-world` starter/example crate.
- Root-level `notes.wasm` with a legacy Notes interface and unknown provenance.

### Owner-approved target requirement

Each task must be associated with an identifiable creator/owner represented by a Soroban `Address`. This is recorded as `OD-OWNER-001`. It does not determine the exact data type layout, interface parameters, key schema, or access-control rules.

### Non-goals for the current documentation work

- Implementing or refactoring the smart contract.
- Adding or wiring tests.
- Changing Cargo manifests, lockfiles, Makefiles, or Wasm artifacts.
- Building a frontend, wallet integration, notification service, or scheduler automation.
- Claiming Testnet deployment, production readiness, or submission compliance.

Whether any of these components belongs in the eventual product remains subject to Owner scope confirmation.

## 5. System Boundary and Assumptions

The current implementation boundary is the Soroban contract and its contract storage. No frontend or off-chain component is present in the audited repository tree.

The target owner-based design assumes a task owner can be represented by Soroban `Address` and can authorize relevant invocations through Soroban's authorization framework. Exact operations requiring authorization remain open.

Task descriptions and other on-chain values must not be described as private. Soroban authorization controls whether a contract invocation is permitted; it does not encrypt public ledger data.

## 6. Constraints and Dependencies

- Root manifest requirement: `soroban-sdk = "25"`.
- Lockfile resolution: `soroban-sdk 25.3.0`.
- Contract crate edition: Rust 2021.
- No repository-pinned Rust toolchain or Stellar CLI version was observed.
- Existing task data and Wasm provenance are unknown; a future schema change may require migration and separate deployment planning.
- Soroban persistent entries have TTL and archival behavior. Storage retention requires an explicit operational policy.
- Testnet deployment evidence and the official bootcamp rubric are not available in the accepted baseline.

## 7. Risks

| Risk | Impact | Current status |
| --- | --- | --- |
| Owner model not implemented | Current functions do not enforce ownership | `SOURCE_VERIFIED` |
| Task ID namespace not decided | Collisions and storage design remain unresolved | `OPEN` |
| Read permission not decided | Owner authorization could be confused with confidentiality | `OPEN` |
| No scheduler test suite | Regressions cannot be demonstrated by current tests | `SOURCE_VERIFIED` |
| Persistent TTL not managed | Records may become archived and need restoration | `SOURCE_VERIFIED` / official protocol reference |
| Wasm interface mismatch | Tracked Wasm cannot be treated as scheduler build output | `SOURCE_VERIFIED` |
| Deployment evidence absent | Testnet claims cannot be made | `NOT_VERIFIED` |

## Related Documents

- [Requirements](02-requirements.md)
- [Business Rules](03-business-rules.md)
- [System Architecture](04-system-architecture.md)
- [Decision Log](decisions/decision-log.md)
