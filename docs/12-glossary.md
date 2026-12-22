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

## Official and Version-Specific References

Accessed 22 December 2026:

1. [Soroban Authorization](https://developers.stellar.org/docs/learn/fundamentals/contract-development/authorization) — Address, `require_auth`, account abstraction, and invocation authorization.
2. [Persisting Data](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/persisting-data) — serialized storage keys, no key enumeration, size constraints, and index design.
3. [Storage Types](https://developers.stellar.org/docs/build/guides/storage/choosing-the-right-storage) — persistent, temporary, and instance storage behavior.
4. [Keep Your Contract's Data Alive](https://developers.stellar.org/docs/build/guides/archival/keep-data-alive) — TTL extension and archival concepts. The current page notes Protocol 30 / SDK 30 examples; use it for concepts and verify APIs against the locked SDK.
5. [Soroban SDK v25.3.0 Address source](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/address.rs) — version-specific `require_auth` APIs.
6. [Soroban SDK v25.3.0 Storage source](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/storage.rs) — version-specific persistent `extend_ttl`.
7. [Soroban SDK v25.3.0 Env source](https://github.com/stellar/rs-soroban-sdk/blob/v25.3.0/soroban-sdk/src/env.rs) — version-specific authorization test helpers.
8. [Contract Testing](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-interactions/tests) — test environment and contract interaction concepts. Confirm examples against SDK 25.3.0.
