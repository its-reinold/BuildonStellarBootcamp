# Testing Strategy

**Status:** `DRAFT`; no test implementation is authorized by this documentation work.

## 1. Current Test Inventory

| Location | Observed state |
| --- | --- |
| `contracts/notes/src/test.rs` | Contains imports and a TODO comment; no `#[test]` function |
| `contracts/notes/src/lib.rs` | Does not declare `mod test`; the placeholder file is not wired into the crate |
| `contracts/hello-world/src/test.rs` | Contains a starter-example test; it does not test scheduler behavior |
| GitHub Actions workflow directory | No `.github/workflows` directory in audited tree |
| Phase 00 test execution | `NOT_RUN / ENVIRONMENT_BLOCKED`; Rust/Cargo/Stellar CLI unavailable |

The scheduler has no established regression-test suite. No test result is claimed in this document.

## 2. Test Layers

| Layer | Goal | Status |
| --- | --- | --- |
| Unit/contract tests | Validate data validation and state transitions in Soroban test host | `PROPOSED` |
| Authorization tests | Verify owner, non-owner, and missing authorization behavior | `PROPOSED` |
| Storage/index tests | Verify key isolation, index consistency, missing entries, and pagination | `PROPOSED` |
| Lifecycle tests | Verify deadline boundary and repeated transitions | `PROPOSED` |
| TTL/archival tests | Verify extension thresholds and restoration process | `PROPOSED` |
| Integration/Testnet tests | Verify a deployed Wasm artifact and external invocation | `DEFERRED`; deployment not authorized |

## 3. Test Matrix

All tests below are proposed. Expected results dependent on an Owner decision are marked `OPEN`. None have been implemented or run.

| Test ID | Requirement / decision | Setup and action | Expected result | Status |
| --- | --- | --- | --- | --- |
| T-001 | FR-01, FR-02 | Create task with owner authorization and future deadline | Task is stored with the authorized owner and initial status | `DRAFT` |
| T-002 | SEC-02 | Attempt create without owner authorization | Authorization failure | `DRAFT` |
| T-003 | SEC-02, OD-02 | Supply owner A but provide authorization only for owner B | Creation rejected | `DRAFT` |
| T-004 | OD-01 | Two owners create the same local ID under owner-scoped policy | Records remain isolated | `OPEN` |
| T-005 | OD-01 | Same ID is reused by one owner | Approved duplicate policy is enforced | `OPEN` |
| T-006 | OD-03 | Non-owner attempts owner-restricted completion | Authorization/access failure if owner-only policy is selected | `OPEN` |
| T-007 | OD-03 | Owner completes before deadline | Status follows approved completion rule | `DRAFT` |
| T-008 | OD-08 | Completion at exact deadline timestamp | Approved equality result (`DONE` or `EXPIRED`) | `OPEN` |
| T-009 | OD-09 | Trigger expiry after deadline from selected actor | State changes only through approved trigger | `OPEN` |
| T-010 | OD-10 | Invoke completion repeatedly before and after deadline | Approved idempotency/terminal-state behavior | `OPEN` |
| T-011 | OD-04 | Non-owner calls get function under owner-restricted read policy | Access denied if that policy is approved | `OPEN` |
| T-012 | OD-04, OD-15 | Inspect ledger state independent of contract read method | Documentation makes no confidentiality claim | `DRAFT` |
| T-013 | FR-07, OD-07 | List tasks for an owner with multiple records | Only that owner's indexed records are returned in defined order/pages | `OPEN` |
| T-014 | OD-11 | Get or mutate a nonexistent task | Approved typed error/optional behavior | `OPEN` |
| T-015 | OD-12 | Create with empty description | Approved validation behavior | `OPEN` |
| T-016 | OD-12 | Create with description above size limit | Approved validation or host-limit behavior | `OPEN` |
| T-017 | SEC-06 | Owner is represented by a contract account that authorizes invocation | Account abstraction authorization succeeds when correctly authorized | `DRAFT` |
| T-018 | OD-13 | Access a persistent entry below selected TTL threshold | Extension occurs only according to approved TTL policy | `OPEN` |
| T-019 | OD-13 | Access an archived entry through approved restore flow | Entry is restored and then accessed as expected | `OPEN` |
| T-020 | OD-14 | Load legacy data after owner-key schema change | Migration outcome is explicit; no owner is fabricated for ownerless legacy records | `OPEN` |
| T-021 | OD-05 | Transfer task from current owner to proposed new owner | Transfer succeeds only with approved acceptance/authorization | `OPEN` |
| T-022 | OD-06 | Cancel/delete task and update any owner index | Record and index state remain consistent | `OPEN` |

## 4. Authorization Test Guidance

The locked SDK is `soroban-sdk 25.3.0`. Its tagged source includes:

- `Env::mock_auths` for selected mocked authorizations.
- `Env::mock_all_auths` for recording-mode authorization.
- `Env::auths` for inspecting authorization trees.
- `Address::require_auth` and `Address::require_auth_for_args`.

Tests should not rely solely on `mock_all_auths()` to prove that a particular owner was required. Verify the recorded authorization address and invocation context, and include negative tests with a non-owner or missing authorization. Confirm exact helper APIs against the locked SDK source before writing tests.

## 5. Deadline and Ledger-Time Tests

Test before, exactly at, and after the deadline. Also test task creation with deadline equal to the current ledger timestamp. Do not substitute wall-clock sleeps for ledger timestamp control. Test-time ledger manipulation must be verified against the SDK 25.3.0 test utilities before implementation.

## 6. Negative and Data-Integrity Tests

Include duplicate IDs, owner mismatch, missing IDs, malformed description boundaries, invalid deadlines, index gaps, deletion/index consistency, and repeated completion. Migration tests must verify that ownerless legacy data is not assigned an invented owner.

## 7. Test Reporting Standard

| Status | Meaning |
| --- | --- |
| `NOT_RUN` | Command/test was not executed |
| `PASS` | Test ran and observed expected result |
| `FAIL` | Test ran and did not meet expectation |
| `BLOCKED` | Test could not run because environment/dependency/decision is unavailable |
| `NOT_APPLICABLE` | Test does not apply to the approved scope |

Record command, working directory, SDK/tool versions, exit code, timestamp, and concise evidence. Documentation review is not a program test.
