# Traceability Matrix

**Status:** `DRAFT` — target requirements and tests are not yet approved or implemented.

| Requirement | Business rule / decision | Current component | Proposed test(s) | Evidence gap |
| --- | --- | --- | --- | --- |
| FR-01 owner association | `OD-OWNER-001` | `Task` has no owner field | T-001, T-004 | `NOT_IMPLEMENTED` |
| FR-02 create owner task | `OD-02`, `OD-12`, `OD-16` | `add_schedule` has no owner parameter | T-001–T-003, T-015–T-016 | `NO_OWNER_AUTH / OPEN_VALIDATION` |
| FR-03 creation authorization | `OD-02` | No `require_auth` | T-002, T-003 | `NOT_IMPLEMENTED` |
| FR-04 owner-scoped identity | `OD-01` | Key is `(TASK, id)` | T-004, T-005 | `OPEN_KEY_SCHEMA` |
| FR-05 deadline evaluation | `OD-08`, `OD-16` | `complete_task` compares ledger timestamp | T-007–T-009 | `SOURCE_BEHAVIOR_ONLY` |
| FR-06 completion authorization | `OD-03`, `OD-09` | No owner auth | T-006, T-009 | `NOT_IMPLEMENTED` |
| FR-07 owner listing | `OD-07` | No list/index method | T-013 | `NOT_IMPLEMENTED` |
| FR-08 update/cancel/transfer | `OD-05`, `OD-06` | No corresponding functions | T-021, T-022 | `OPEN_SCOPE` |
| FR-09 missing task behavior | `OD-11` | `expect` in get/complete | T-014 | `OPEN_ERROR_POLICY` |
| FR-10 duplicate IDs | `OD-01` | Existing key overwritten | T-004, T-005 | `SOURCE_RISK / OPEN_POLICY` |
| FR-11 description validation | `OD-12` | No explicit validation | T-015, T-016 | `OPEN_VALIDATION` |
| FR-12 expiration lifecycle | `OD-08`, `OD-09`, `OD-10` | Explicit call recalculates state | T-008–T-010 | `OPEN_LIFECYCLE` |
| SEC-01 Address identity | `OD-OWNER-001` | `Address` imported but unused | T-001, T-017 | `NOT_IMPLEMENTED` |
| SEC-02 Owner authorization | `OD-02`, `OD-03` | No `require_auth` | T-002, T-003, T-006 | `NOT_IMPLEMENTED` |
| SEC-03 Read access | `OD-04`, `OD-15` | Public function without auth | T-011, T-012 | `OPEN_READ_POLICY` |
| SEC-04 Account abstraction | `OD-02` | Not exercised | T-017 | `NO_TEST` |
| DATA-01 Task owner | `OD-OWNER-001` | No owner field | T-001 | `NOT_IMPLEMENTED` |
| DATA-02 Stable key | `OD-01`, `OD-14` | Global task key | T-004, T-020 | `OPEN_SCHEMA` |
| DATA-03 Owner index | `OD-07` | No index | T-013 | `NOT_IMPLEMENTED` |
| DATA-04 Bounded entries | `OD-07` | No index model | T-013 | `OPEN_INDEX_DESIGN` |
| DATA-05 Migration | `OD-14` | Legacy ownerless records | T-020 | `NO_MIGRATION_PLAN` |
| NFR-05 TTL/retention | `OD-13` | Persistent storage, no source TTL extension | T-018, T-019 | `OPEN_RETENTION` |
| OPS-01 Reproducible build | Build gate | Makefile and Cargo workspace | Build verification after authorization | `NOT_RUN` |
| OPS-02 Deployment evidence | `OD-17` | No verified deployment record | Separate integration evidence | `NO_EVIDENCE` |

## Gap Legend

- `NOT_IMPLEMENTED`: target requirement is absent from the current implementation.
- `NO_TEST`: no test exists or no test is wired for the scenario.
- `OPEN_DECISION`: Owner policy is unresolved.
- `NO_EVIDENCE`: deployment/build/runtime claim is not proven.
- `SOURCE_BEHAVIOR_ONLY`: documented behavior is observed in source but has not been accepted as product policy.

This matrix is intended to be updated after Owner decisions and later authorized implementation. Do not report 100% traceability coverage while target features, tests, or evidence are missing.
