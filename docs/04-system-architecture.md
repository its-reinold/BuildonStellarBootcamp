# System Architecture

**Status:** Current architecture is `SOURCE_VERIFIED`; owner-based target is `PROPOSED`.

## 1. System Context — Current Repository

The repository contains a Rust Cargo workspace and two crates. The `notes` package contains the current scheduler source. The `hello-world` package is a starter/example contract. A root `notes.wasm` artifact is tracked but has a Notes interface that differs from the current scheduler source.

```mermaid
flowchart LR
    Client["External client / caller<br/>(not included in repository)"]
    RPC["Stellar RPC / Soroban host<br/>(external network component)"]
    Scheduler["contracts/notes<br/>SchedulerContract"]
    Store[("Contract persistent storage")]
    Hello["contracts/hello-world<br/>starter example"]
    Wasm["root notes.wasm<br/>legacy Notes interface"]

    Client --> RPC
    RPC --> Scheduler
    Scheduler <--> Store
    Hello -. "separate workspace crate" .- Scheduler
    Wasm -. "not proven to be scheduler build output" .- Scheduler
```

The client, RPC endpoint, and network are external context, not tracked application components. The diagram does not claim a deployment exists.

## 2. Current Repository Components

| Component | Responsibility / observation | Evidence |
| --- | --- | --- |
| Root Cargo workspace | Includes `contracts/*`; resolver 2; workspace SDK requirement `25` | Root `Cargo.toml` |
| `contracts/notes` | Package name `notes`; current `SchedulerContract` implementation | Crate manifest and `src/lib.rs` |
| `contracts/notes/src/test.rs` | Placeholder TODO; not included by `mod test` in `lib.rs` | Current source |
| `contracts/hello-world` | Separate starter/example contract | Its source defines `hello` |
| `notes.wasm` | 2,546-byte artifact with `create_note`, `delete_note`, `get_notes`, and `Note` interface | Phase 00 artifact inspection; provenance unknown |

## 3. Current Call and Data Flow

```mermaid
sequenceDiagram
    participant Caller
    participant Contract as SchedulerContract
    participant Storage as Persistent Storage

    Caller->>Contract: add_schedule(id, description, deadline)
    Contract->>Contract: Compare deadline with ledger timestamp
    alt deadline is in the future
        Contract->>Storage: set((TASK, id), Task{PENDING})
    else deadline <= current timestamp
        Contract-->>Caller: panic
    end
    Caller->>Contract: complete_task(id)
    Contract->>Storage: get((TASK, id))
    Contract->>Contract: Compare current timestamp with deadline
    Contract->>Storage: set updated Task status
    Caller->>Contract: get_schedule(id)
    Contract->>Storage: get((TASK, id))
    Storage-->>Contract: Task
    Contract-->>Caller: Task
```

This flow describes current source only. It does not include owner authentication, owner-index lookup, a listing method, or external expiry automation because none is implemented.

## 4. Target Owner-Based Conceptual Architecture

```mermaid
flowchart LR
    Owner["Owner Address<br/>Stellar account or contract account"]
    Client["Future wallet/client<br/>not currently present"]
    Host["Soroban authorization host"]
    Contract["SchedulerContract<br/>target design"]
    Primary[("Task records<br/>owner-associated")]
    Index[("Owner task index<br/>if listing is approved")]

    Owner --> Client
    Client -->|"invoke + authorization payload"| Host
    Host -->|"authorized invocation"| Contract
    Contract -->|"read/write"| Primary
    Contract -->|"maintain index"| Index
```

All components beyond the current contract/storage boundary are conceptual. The target diagram does not choose final function signatures, owner-only completion, public reads, or listing implementation.

## 5. Storage and Indexing Constraints

Soroban contract storage is a map keyed by serialized `Val` data. It does not provide a host function to enumerate every key. If per-owner listing is required, the contract must keep an index.

Storage entries are read and written as whole units. A single growing `Vec` or `Map` under one key is rewritten in full and can reach entry-size limits. Separate per-task index entries are a candidate for scalability, but require a stable sequence/cursor design.

See [Smart Contract Specification](05-smart-contract-specification.md) for alternatives and [the official storage reference](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/persisting-data).

## 6. Trust Boundaries

- **External caller/client:** supplies invocation arguments and gathers the required authorization.
- **Soroban host:** validates address authorization according to the Soroban authorization framework.
- **Contract:** applies project-specific ownership and business rules.
- **Contract storage:** records task data controlled by the contract.
- **Public ledger observer:** may inspect on-chain state independently of method-level read checks.

An `Address` is opaque and host-managed. Do not implement custom signature parsing or assume every owner is a traditional account address.

## 7. Security and Privacy

Authorization establishes permission to invoke a contract operation. It does not make public ledger data confidential. Owner restriction can prevent unauthorized contract-mediated mutations or reads if approved, but it cannot hide public storage from ledger observers.

The current source has no owner association or authorization calls. Security behavior for the target remains a specification requirement, not a verified feature.

## 8. Architectural Gaps

1. No owner field or owner-specific key.
2. No Soroban `require_auth` call.
3. No owner lookup/listing index.
4. No test module wired for the scheduler.
5. Persistent storage has no explicit TTL-extension/retention procedure.
6. Root Wasm artifact interface does not match the current scheduler source.
7. No frontend, wallet client, deployment scripts, or CI workflow directory in the audited tree.
