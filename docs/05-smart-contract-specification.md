# Smart Contract Specification

**Status:** Current API and storage are `SOURCE_VERIFIED`. Owner-based target design is `PROPOSED` / `OPEN`.

## 1. Contract Identity

| Item | Current value |
| --- | --- |
| Repository | `its-reinold/BuildonStellarBootcamp` |
| Source | `contracts/notes/src/lib.rs` |
| Package directory/name | `contracts/notes` / `notes` |
| Public contract type | `SchedulerContract` |
| SDK requirement | Root manifest `soroban-sdk = "25"` |
| Locked SDK | `25.3.0` in `Cargo.lock` |

## 2. Current Data Model

`Task` currently contains:

| Field | Rust type | Observed meaning |
| --- | --- | --- |
| `id` | `u64` | Task identifier |
| `description` | `String` | Task description |
| `deadline` | `u64` | Deadline; source comment calls it a Unix timestamp |
| `status` | `Symbol` | `PENDING`, `DONE`, or `EXPIRED` examples |

There is no owner field. The Owner-approved direction requires owner association, but the exact Rust representation remains undecided.

## 3. Current Public Functions

### `add_schedule(env: Env, id: u64, description: String, deadline: u64)`

- Builds key `(symbol_short!("TASK"), id)`.
- Panics if deadline is less than or equal to the current ledger timestamp.
- Creates `Task` with `PENDING`.
- Writes to persistent storage.
- Does not check duplicate ID.
- Does not receive an owner `Address` or call `require_auth`.

### `complete_task(env: Env, id: u64)`

- Loads task using `expect("Tugas tidak ditemukan")`.
- Sets `EXPIRED` only if current ledger timestamp is greater than deadline.
- Sets `DONE` for equality or earlier timestamps.
- Recalculates on each call; a prior `DONE` may later become `EXPIRED`.
- Does not authenticate an owner.

### `get_schedule(env: Env, id: u64) -> Task`

- Loads by the same key.
- Uses `expect("Jadwal tidak ditemukan")` for a missing entry.
- Does not authenticate an owner.

These are current source signatures and behavior, not the intended target API.

## 4. Current Storage Layout

Current key: tuple `(symbol_short!("TASK"), id)` in persistent storage.

Consequences:

- The key does not include an owner.
- Reusing an ID overwrites the existing record.
- No listing/index key exists.
- No persistent TTL extension appears in the current scheduler source.

## 5. Owner-Based Target Requirement

`OWNER_DECIDED`: each task must be associated with its creator/owner, represented by a Soroban `Address` (`OD-OWNER-001`).

Soroban SDK `Address` is opaque and may represent a Stellar account or contract account. SDK v25.3.0 exposes `Address::require_auth()` and `Address::require_auth_for_args()`; the latter permits explicit customization of the authorized argument set. The host enforces the address's authentication policy and replay protection.

No exact function signature or authorization matrix is approved by the Owner.

## 6. Proposed Interface Options

The following are illustrative options only. Do not treat them as approved API declarations.

| Operation | Option A: owner scoped | Option B: global task ID |
| --- | --- | --- |
| Create | `add_schedule(owner: Address, id: u64, ...)`; require owner authorization | `add_schedule(owner: Address, id: u64, ...)`; require owner authorization, global ID uniqueness |
| Complete | `complete_task(owner: Address, id: u64)`; load the owner/id record and require owner or approved actor | `complete_task(id: u64)`; load record and require stored owner or approved actor |
| Get | `get_schedule(owner: Address, id: u64)` | `get_schedule(id: u64)` |
| List | Requires owner index | Requires owner index |
| Main trade-off | Same local ID can exist for different owners | Global allocator/collision policy required |

A contract does not receive an automatically trusted application-level user identity merely because a function was invoked. The target contract must receive or resolve the address it intends to authorize, and use `require_auth` on the appropriate address. The exact call pattern remains open.

## 7. Storage Key Alternatives

### Option A — Composite owner/task key

Illustrative key:

```rust
#[contracttype]
pub enum DataKey {
    Task(Address, u64),
}
```

Conceptual serialized form: a vector containing the variant symbol followed by owner Address and task ID. This creates a direct record key per owner and task. It does not alone solve owner task listing.

### Option B — Global task key with owner in the value

Illustrative key: `Task(u64)`; value includes `owner: Address`.

This makes the ID global. Every owner-restricted mutation must load the stored record and compare/authorize its owner. An owner listing index is still required if listing is in scope.

### Option C — Owner-local sequence and item index

Illustrative keys:

```rust
#[contracttype]
pub enum DataKey {
    Task(Address, u64),
    OwnerNextSequence(Address),
    OwnerTaskAt(Address, u64),
}
```

The contract allocates an owner-local sequence and stores an index entry per task. This avoids a single unbounded vector and can support page-oriented enumeration by sequence. It adds counter/index writes and requires decisions about gaps, deletion, ordering, and ID exposure.

### Proposed direction for review

Option A plus a separate per-owner index entry is a reasonable starting proposal if owner-local IDs are desired and listing is required. It is not selected. The Owner must decide ID namespace and listing scope first.

Keep storage key variants in one `#[contracttype]` enum. Soroban serializes variant names and fields; variants with matching serialized names/field types can collide. Renaming a variant changes the serialized key and is a migration concern. Do not use a muxed address as a storage key; use an appropriate `Address` value.

## 8. Authorization Matrix

| Operation | Current source | Target policy | Status |
| --- | --- | --- | --- |
| Create | No owner parameter or auth | Owner Address authorizes creation | `PROPOSED` |
| Complete on time | No auth | Owner-only, delegated, or alternate policy | `OPEN` |
| Mark expired | No auth | Owner-triggered or permissionless trigger | `OPEN` |
| Get one | No auth | Public or owner-restricted contract method | `OPEN` |
| List | Not implemented | Public or owner-restricted | `OPEN` |
| Update | Not implemented | Owner/delegate policy | `OPEN` |
| Cancel/delete | Not implemented | Owner/delegate policy | `OPEN` |
| Transfer | Not implemented | Current-owner plus possible new-owner acceptance | `OPEN` |

A method-level read gate does not provide confidentiality for data stored on a public ledger.

## 9. Error Model

Current code uses `panic!` and `expect` strings. A future typed error enum or `Result` response could make client behavior more explicit, but would alter the API and error model. This is a proposal under `OD-11`; no code change is authorized by this specification task.

## 10. TTL, Archival, and Restoration

Persistent storage entries can be archived when TTL expires and restored later. Reads and writes do not themselves extend TTL. SDK v25.3.0 exposes key-specific `persistent().extend_ttl(key, threshold, extend_to)`. TTL values and rent costs are network settings; exact numbers must not be hard-coded from a current documentation example.

Define retention, who pays extension fees, whether extension happens on access, whether a keeper is used, and restoration expectations before implementation (`OD-13`).

## 11. SDK Compatibility

- Repository root manifest: `soroban-sdk = "25"`.
- Lockfile: `soroban-sdk 25.3.0`.
- SDK v25.3.0 source confirms `Address::require_auth`, `Address::require_auth_for_args`, `Env::mock_auths`, `Env::mock_all_auths`, `Env::auths`, and key-specific persistent `extend_ttl`.
- Current Stellar documentation pages may show Protocol 30 / SDK 30 examples. Treat those examples as conceptual unless verified against the pinned SDK tag. Version-specific SDK source links are listed in [Build and Verification](08-build-and-verification.md) and [Glossary](12-glossary.md).

## 12. Compatibility and Migration

Changing from `(TASK, id)` to an owner-scoped key changes key identity and may require migrating existing task entries. Existing records have no owner field, so an owner cannot be safely inferred from current data. A migration plan requires deployment state, current records, and Owner policy. No migration is specified or performed here.
