# Business Rules

**Status:** `DRAFT`  
**Approved decision:** `OD-OWNER-001` — owner-based task ownership.

## 1. Owner Model

`OWNER_BASED` means each task is conceptually associated with the creator/owner represented by a Soroban `Address`. This is the only approved owner-model decision.

The following remain open:

- How the owner address enters the function interface.
- Whether the owner is immutable or transferable.
- Which operations require the owner's authorization.
- Whether an owner can delegate task operations.
- Whether reading/listing requires contract-level owner authorization.

Soroban `Address` is opaque and host-managed. It may represent a Stellar account or a contract account. The contract should rely on the Soroban authorization framework rather than inspecting key material or assuming a single wallet type.

## 2. Task Identity and Duplicate-ID Handling

Current source behavior: the key is `(symbol_short!("TASK"), id)`. It has no owner component. Reusing an ID overwrites the previous stored value.

| Option | Identity | Advantages | Trade-offs | Status |
| --- | --- | --- | --- | --- |
| A | Composite `(owner, task_id)` | Local IDs can repeat across owners; direct owner-scoped lookup | Owner address must be part of calls/keys; listing still needs an index | `PROPOSED` |
| B | Global `task_id`, owner in value | Simple globally addressable task key | Global collision/allocator policy; listing still needs an owner index | `PROPOSED` |
| C | Owner-local monotonic sequence | Owner-scoped IDs can be allocated by contract; predictable listing sequence | Counter/index consistency and ID allocation policy needed | `PROPOSED` |

**Open decision:** `OD-01`. Do not silently choose a namespace or infer whether IDs are client-supplied.

## 3. Creation Rules

### Current source behavior

- Function: `add_schedule(env, id, description, deadline)`.
- Rejects `deadline <= env.ledger().timestamp()`.
- Stores `PENDING`.
- Does not check for an existing ID.
- Does not accept or store an owner address.
- Does not call `require_auth`.

### Target rule options

- Owner address must be associated with the new record (`OWNER_DECIDED` concept).
- A candidate design receives an owner `Address` and requires its authorization before persisting the task (`PROPOSED`).
- Whether task ID is provided by the client or allocated by the contract is `OPEN`.
- Empty and maximum description length are `OPEN` (`OD-12`).
- Deadline boundary and accepted timestamp range are `OPEN` (`OD-16`).

## 4. Completion Authorization

Possible policies:

1. **Owner-only completion:** the stored owner authorizes every completion call.
2. **Owner or delegate:** the owner can approve a delegate or authorized invocation.
3. **Permissionless status trigger:** anyone may invoke a late-expiration transition, while only the owner can mark a task completed on time.
4. **Separate completion and expiry operations:** each has an explicit actor and authorization rule.

These options have different implications. Owner-based task ownership does not automatically mean all state transitions must be owner-only. See `OD-03` and `OD-09`.

## 5. Read and Listing Permissions

Read models remain open:

- **Public retrieval:** no contract-level authorization for `get_schedule`.
- **Owner-restricted method:** require the stored owner address before returning a record.
- **Hybrid:** public status/metadata with owner-authorized detailed operations.

Contract-level read authorization is not confidentiality. Data stored on the public ledger may be inspected outside the contract method. Do not describe owner checks as hiding descriptions or other ledger data. See `OD-04` and `OD-15`.

Task listing is not implemented. Soroban has no host function to list contract storage keys. If listing is required, the contract must maintain an explicit index. A single growing `Vec` stored under one owner key can create entry-size and write-cost problems; an item-per-entry index is a candidate design, not an approved policy.

## 6. Deadline and Expiration Rules

Current source comparison:

- At creation, `deadline <= ledger.timestamp()` fails.
- On completion, `ledger.timestamp() > deadline` sets `EXPIRED`.
- At exact equality, status becomes `DONE`.
- Status is evaluated only when `complete_task` executes; no background process is present.

Unresolved policies:

- Equality: `DONE` or `EXPIRED` (`OD-08`).
- Expiration actor/trigger (`OD-09`).
- Whether `DONE` is terminal (`OD-10`).
- Timestamp accepted range and semantics (`OD-16`).

Do not interpret ledger timestamp as a continuously running timer. A smart contract state changes only through an invocation or other ledger operation.

## 7. Repeated Completion

Current source recalculates status every time `complete_task` is called. A task marked `DONE` can later become `EXPIRED` if invoked after its deadline.

Possible policies:

- Idempotent: first terminal status is retained.
- Re-evaluated: status follows the latest invocation timestamp.
- Separate status and completion timestamp: task completion is recorded once, while lateness is represented separately.

No policy is selected. See `OD-10`.

## 8. Missing Task and Errors

Current `complete_task` and `get_schedule` use `expect` when an entry is missing. A future typed contract error or optional return may be easier for clients to handle, but this is a proposal. See `OD-11`.

## 9. Description Constraints

Current source has no explicit empty-description or maximum-length validation. Define:

- whether empty descriptions are allowed;
- maximum byte length (not merely visual character count);
- UTF-8 requirements;
- normalization policy, if any.

These are open under `OD-12`.

## 10. Update, Cancel, Delete, Transfer, and Listing

| Capability | Current source | Target status |
| --- | --- | --- |
| Update description/deadline | Not present | `OPEN` |
| Cancel | Not present | `OPEN` |
| Delete | Not present | `OPEN` |
| Transfer owner | Not present | `OPEN` |
| Delegate | Not present | `OPEN` |
| List by owner | Not present | `OPEN` |
| Expire without owner call | Not present | `OPEN` |

Each operation requires its own authorization, state-transition, indexing, and error policy.

## 11. Persistence and Retention

Current code uses persistent storage and does not call `persistent().extend_ttl`. Persistent data can be archived when its TTL expires and restored later. Reading/writing does not extend TTL. Storage retention is therefore not equivalent to an unconditional permanent-availability guarantee.

Owner responsibility, contract-side extension, off-chain keeper, retention period, fee payer, and restoration procedures remain open under `OD-13`.
