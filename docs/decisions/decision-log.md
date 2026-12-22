# Decision Log

**Status:** `DRAFT`  
**Owner decision:** Task ownership model is `OWNER_BASED`.

## OD-OWNER-001 — Task Ownership Model

| Field | Value |
| --- | --- |
| Status | `DECIDED` |
| Decision | `OWNER_BASED` |
| Authority | Project Owner |
| Meaning | Every task must be conceptually associated with an identifiable creator/owner represented by a Soroban `Address`. |
| Scope | Product-level ownership model only |
| Does not decide | Rust signature, key schema, task-ID namespace, create/complete/read authorization matrix, transfer, delegation, listing/indexing, or migration |
| Implementation | Not yet implemented in current source |
| Evidence | Explicit Project Owner instruction referenced in the Phase 02 restructure directive |

This decision must be preserved. Do not broaden it into a claim that every operation is owner-only or that task data is private.

## Open Decision Register

All decisions below are `OPEN`. GPT-01 may compare options and recommend a path, but must not choose for the Project Owner.

| ID | Decision | Options / context | Impact |
| --- | --- | --- | --- |
| OD-01 | Task ID namespace | Global uniqueness vs owner-scoped IDs; composite key vs global key | Storage key, collision policy, retrieval and migration |
| OD-02 | Creation authorization | Explicit owner Address input with `require_auth`, or another approved identity binding | Prevents creating records on behalf of an unconsenting owner |
| OD-03 | Completion authorization | Owner-only, delegated, or another policy | Who may mark a task done |
| OD-04 | Read permissions | Public retrieval vs contract-level owner-restricted reads vs hybrid | Client behavior; method gate does not provide ledger confidentiality |
| OD-05 | Ownership transfer | No transfer, owner-only transfer, or two-party acceptance | Owner field and index updates |
| OD-06 | Update/cancel/delete | Which mutation operations exist and who may invoke them | API, errors, lifecycle and storage |
| OD-07 | Task listing/indexing | No listing, owner sequence index, per-owner index entries, or another model | Entry count, pagination, write cost and contention |
| OD-08 | Deadline equality | Completion exactly at deadline is on time or late | State transition guard |
| OD-09 | Expiration authority | Owner-triggered, permissionless trigger, external keeper, or read-time derivation | Authorization, fees, and state update trigger |
| OD-10 | Repeated completion | Terminal/idempotent vs re-evaluate state on each call | State machine and API behavior |
| OD-11 | Missing-task semantics | Panic, typed contract error, or optional result | Client and test behavior |
| OD-12 | Description constraints | Empty value, max bytes, encoding, normalization | Validation and resource limits |
| OD-13 | TTL and retention | Retention horizon, extension actor/payer, restoration and operational process | Availability expectations and rent |
| OD-14 | Migration compatibility | Existing ownerless records, legacy storage keys, deployed Wasm | Upgrade safety and data ownership cannot be inferred |
| OD-15 | Task privacy and visibility | Public ledger data vs application-level access restrictions | User expectations and threat model |
| OD-16 | Time representation and semantics | Timestamp units, accepted range, equality and network time semantics | Deadline correctness |
| OD-17 | Deployment target/evidence standard | Testnet/Mainnet target and evidence required before a deployment claim | Release and submission readiness |

## Suggested Review Order

1. OD-01 and OD-07 together, because ID namespace and listing are coupled.
2. OD-02 through OD-04, because ownership and access control are coupled.
3. OD-08 through OD-10 and OD-16, because lifecycle semantics are coupled.
4. OD-13 and OD-14, because storage lifecycle and migration depend on the key/value design.
5. OD-05, OD-06, OD-12, OD-15, and OD-17, as product scope and operational policies.

## Recommendations Are Not Decisions

A future GPT-01 recommendation should state the alternatives and evidence. A decision becomes `DECIDED` only after an explicit Project Owner response. Do not mark an item approved based on a manager review or an inferred preference.
