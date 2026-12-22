# Glossary

| Term | Definition | Project-specific note |
| --- | --- | --- |
| DApp | Decentralized application. | The current repository contains smart-contract crates, not a complete frontend DApp. |
| Soroban | Stellar's smart-contract platform and execution environment. | The project uses the Rust Soroban SDK. |
| Contract | A deployed Soroban program with contract state and public methods. | `SchedulerContract` is the Rust contract type in source; deployment is not verified. |
| Task | A scheduled record with ID, description, deadline, and status. | Current source has no owner field. |
| Task owner | Address associated with creating/owning a task. | `OWNER_BASED` is Owner-approved; exact implementation semantics are open. |
| Address | Soroban host-managed opaque account identifier. | Can represent a Stellar account or contract account; not merely a printable G-address string. |
| Authorization | Permission check for an invocation. | `Address::require_auth` delegates authentication/authorization enforcement to Soroban host rules. |
| Authentication | Determining whether an asserted identity has valid authority. | Separate from the contract's decision about whether an operation is permitted. |
| `require_auth` | SDK method requiring the address to authorize the current contract invocation context. | Present in SDK v25.3.0; not used by current scheduler source. |
| `require_auth_for_args` | SDK method with an explicitly customized authorization argument set. | Present in SDK v25.3.0. |
| Ledger timestamp | Timestamp exposed through `env.ledger().timestamp()`. | Current source compares this value to the task's `u64` deadline. Do not substitute client wall-clock time. |
| Deadline | Task timestamp after which the current source classifies a completion as expired. | Equality currently maps to `DONE`; desired product boundary remains open. |
| Persistent storage | Soroban contract-data storage whose expired entries are archived rather than automatically deleted. | Current scheduler uses persistent storage; it has no key-specific TTL extension call. |
| Temporary storage | Contract-data storage that is deleted when its TTL expires. | Not used by current scheduler. |
| Instance storage | Storage attached to a contract instance, with size constraints and shared instance TTL. | Not used for task records in current source. |
| TTL | Time-to-live measured in ledger counts for which a ledger entry remains live. | Exact lifetimes are network settings and must be checked for the target network. |
| Archival | Moving expired persistent/instance entries out of live ledger state. | Archived data may need a restore operation before access. |
| Restoration | Returning an archived entry to live ledger state through a transaction restore mechanism. | Not verified or operationally documented for this project. |
| Wasm | WebAssembly binary used for contract deployment/execution. | Tracked `notes.wasm` has a Notes interface and unverified provenance. |
| Testnet | Stellar public test network. | No verified SchedulerContract deployment is established. |
| Task index | Additional storage structure enabling owner task listing. | Not present; a design is needed because contract storage keys cannot be enumerated by a host function. |
| Contract account | An address implemented by a smart contract that can provide custom authentication. | Soroban `Address` can represent contract addresses as well as Stellar accounts. |
| Test host | In-memory Soroban execution environment used by SDK tests. | Test utilities are available through the `testutils` feature in the crate manifest. |
| Traceability | Links between requirements, business rules, functions, tests, and evidence. | See [Traceability Matrix](11-traceability-matrix.md). |

## Official Source Register

Access date for all live Stellar Developer Documentation pages: **22 December 2026** (Asia/Jakarta). The source code links are pinned to the immutable SDK tag `v25.3.0`, matching the resolved SDK version in this repository's `Cargo.lock`.

| Source ID | Title and canonical URL | Claims supported | Version applicability |
| --- | --- | --- | --- |
| SOR-01 | [Authorization](https://developers.stellar.org/docs/learn/fundamentals/contract-development/authorization) | `Address` is host-managed and opaque; `require_auth` and `require_auth_for_args` request authorization for an invocation; Soroban host authorization supports account abstraction and replay prevention. | Current official concepts. API method existence cross-checked against SDK `v25.3.0` in SOR-05. The page is not a version-pinned code sample. |
| SOR-02 | [Persisting Data](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/persisting-data) | Storage keys are serialized; `#[contracttype]` enum variants are a common key pattern; no host function enumerates contract storage keys; indexes must be maintained by the contract; entry size and whole-entry access affect data-model design. | Current official protocol/storage guidance. Serialization and indexing concepts apply; exact compile-time API usage must be checked against SOR-06. |
| SOR-03 | [How to choose the right storage type](https://developers.stellar.org/docs/build/guides/storage/choosing-the-right-storage) | Persistent, temporary, and instance storage have different rent and TTL-expiration outcomes; persistent entries are archived and can be restored; temporary entries are deleted on expiry. | Current official network/storage guidance. Network TTL values and rent rates change by network settings; do not copy numeric examples as constants. |
| SOR-04 | [Keep your contract's data alive](https://developers.stellar.org/docs/build/guides/archival/keep-data-alive) | Reads/writes do not extend TTL; extension requires explicit operation or contract call; retention may involve scheduled extension and restoration procedures. | The current page explicitly describes Protocol 30 and SDK 30 examples. Use its lifecycle concepts only; the method shape for the project is separately checked against SOR-06 (SDK 25.3.0). |
| SOR-05 | [Soroban SDK v25.3.0 — address.rs](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/address.rs) | The locked SDK source defines `Address::require_auth` and `Address::require_auth_for_args`. | Exact version match: `v25.3.0`. |
| SOR-06 | [Soroban SDK v25.3.0 — storage.rs](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/storage.rs) | The locked SDK source defines key-specific `Persistent::extend_ttl(key, threshold, extend_to)`. | Exact version match: `v25.3.0`. |
| SOR-07 | [Soroban SDK v25.3.0 — env.rs](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/env.rs) | The locked SDK test environment source defines `Env::mock_auths`, `Env::mock_all_auths`, and `Env::auths`. | Exact version match: `v25.3.0`. |
| SOR-08 | [Contract Tests](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-interactions/tests) | Smart-contract tests run through the Soroban SDK test environment; test utilities are required for authorization mocking and contract-test setup. | Current official testing guidance. The SDK version shown by current docs may differ; verify example APIs against SOR-07 before implementation. |

## Version Compatibility Notes

- The repository root manifest requires `soroban-sdk = "25"`; `Cargo.lock` resolves the actual dependency to `25.3.0`.
- SOR-05, SOR-06, and SOR-07 are version-pinned source references and were inspected for API existence.
- The live developer-doc pages are useful for protocol concepts, but their examples may target newer protocol/SDK versions. No snippet from an SDK 30 page should be copied into this SDK 25.3.0 project without version-specific verification.
- Network TTL values, maximum entry sizes, fees, and resource limits are network settings. Record the target network and query current settings when a future approved implementation or deployment task requires exact values.
