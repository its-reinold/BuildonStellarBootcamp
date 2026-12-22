# Requirements

**Status:** `DRAFT_NOT_APPROVED`  
**Approved product decision:** `OD-OWNER-001` — Task ownership model is `OWNER_BASED`.

## 1. Requirement Status and Evidence

Requirements are classified as:

- `OWNER_DECIDED`: explicitly approved by the Project Owner.
- `SOURCE_VERIFIED`: current implementation behavior confirmed in the recorded source.
- `PROPOSED`: a recommended target requirement pending Owner review.
- `OPEN`: needs an Owner decision before implementation.
- `NOT_VERIFIED`: evidence is missing.

A requirement may be decided at the product level while its technical realization remains open.

## 2. Functional Requirements

| ID | Requirement | Priority | Status | Rationale / evidence |
| --- | --- | --- | --- | --- |
| FR-01 | Every task must be associated with an identifiable creator/owner represented by a Soroban `Address`. | Must | `OWNER_DECIDED` | `OD-OWNER-001`; current `Task` has no owner field. |
| FR-02 | The contract must create a task with an owner association, task identifier, description, deadline, and initial status. | Must | `PROPOSED` | Exact signature, ID namespace, and validation are open. |
| FR-03 | A task-creation invocation must be authorized by the address stored as its owner. | Must | `PROPOSED` | `require_auth` is a candidate; authorization policy requires approval. |
| FR-04 | The contract must retrieve a task using a stable identity that includes or resolves its owner. | Must | `PROPOSED` | Composite owner/task key is one option; ID strategy is `OD-01`. |
| FR-05 | The contract must evaluate completion against the task deadline and current ledger timestamp. | Must | `SOURCE_VERIFIED` current logic; target policy `OPEN` | Current comparison is strict greater-than for `EXPIRED`. |
| FR-06 | Only the permitted actor(s) may change task status. | Must | `OPEN` | Owner-only completion vs permissionless expiration trigger is undecided. |
| FR-07 | The contract must support task listing by owner. | Should | `OPEN` | Listing is not in current source; indexing design is needed. |
| FR-08 | The contract may support task update, cancellation, deletion, or transfer. | Could | `OPEN` | Not present in current source. Each operation needs its own policy. |
| FR-09 | The contract must define consistent behavior for missing task records. | Must | `OPEN` | Current code uses `expect`; typed error vs panic is undecided. |
| FR-10 | The contract must define duplicate task-ID behavior within one owner's namespace. | Must | `OPEN` | Current global key is overwritten on reuse. |
| FR-11 | The contract must define description constraints. | Should | `OPEN` | No explicit empty-string or maximum-length rule is present. |
| FR-12 | Expiration status must be represented consistently and triggered by a defined actor or read-time rule. | Must | `OPEN` | Current source updates status only when `complete_task` is invoked. |

## 3. Non-Functional Requirements

| ID | Requirement | Priority | Status |
| --- | --- | --- | --- |
| NFR-01 | Storage keys and owner association must be deterministic and documented. | Must | `PROPOSED` |
| NFR-02 | Storage/index design must account for Soroban entry-size limits, read/write granularity, and transaction footprint. | Must | `PROPOSED` |
| NFR-03 | The authorization model must use Soroban `Address` authorization rather than a custom signature scheme unless a specific need is approved. | Must | `PROPOSED` |
| NFR-04 | The contract must not claim confidentiality for on-chain task data. | Must | `OWNER/PROTOCOL CONSTRAINT` |
| NFR-05 | Storage retention and archival/restoration expectations must be documented. | Must | `OPEN` |
| NFR-06 | The implementation must be reproducibly buildable against the manifest and lockfile. | Must | `NOT_VERIFIED` |
| NFR-07 | Behavior must be covered by contract-level tests after implementation is authorized. | Must | `PROPOSED` |
| NFR-08 | Requirements, business rules, tests, and evidence must be traceable by stable IDs. | Should | `PROPOSED` |

## 4. Security and Authorization Requirements

- `SEC-01`: the task owner must be a Soroban `Address`, not an unchecked display string (`OWNER_DECIDED` concept; technical field proposal pending).
- `SEC-02`: create authorization must bind the address whose identity is stored as task owner (`PROPOSED`).
- `SEC-03`: mutation authorization must be explicit per operation (`OPEN`).
- `SEC-04`: the contract must not rely on an arbitrary caller-supplied owner without validating authorization and record identity (`PROPOSED`).
- `SEC-05`: reads must not be described as private merely because the contract may require authorization for a method (`PROTOCOL CONSTRAINT`).
- `SEC-06`: a Stellar `Address` may represent an account or a contract account; do not hard-code an assumption that only G-address accounts can own tasks (`OFFICIAL_REFERENCE`).

## 5. Data Requirements

- `DATA-01`: each task must be linked to its owner address.
- `DATA-02`: task identity must be collision-safe within the approved namespace.
- `DATA-03`: owner listing, if required, needs an explicit index because Soroban contract storage does not provide a host function to enumerate all keys.
- `DATA-04`: index structures must avoid a single unbounded `Vec` or `Map` that is rewritten in full for each task.
- `DATA-05`: key and value layout changes must include a migration assessment.

All data requirements except the owner association are `PROPOSED` or `OPEN`.

## 6. Acceptance Criteria (Draft)

| ID | Acceptance criterion | Status |
| --- | --- | --- |
| AC-01 | Every created task has exactly one stored owner `Address` associated with its creation authorization. | `DRAFT` |
| AC-02 | A caller cannot create a task on behalf of another address without that address authorizing the invocation. | `DRAFT` |
| AC-03 | Two distinct owners can use the same local task ID if owner-scoped IDs are approved; otherwise the selected global policy is enforced. | `OPEN` |
| AC-04 | A non-owner cannot perform an owner-restricted mutation. | `OPEN` |
| AC-05 | Read behavior matches the approved public/owner-restricted policy. | `OPEN` |
| AC-06 | Listing returns only tasks for the requested owner and obeys the approved pagination/index model. | `OPEN` |
| AC-07 | Deadline behavior is deterministic for before, equal-to, and after-deadline cases. | `OPEN` |
| AC-08 | Repeated completion follows the approved idempotency/terminal-state rule. | `OPEN` |
| AC-09 | Missing-task and duplicate-ID behavior match approved error/policy semantics. | `OPEN` |
| AC-10 | Task data and indexes follow the approved TTL, archival, and restoration policy. | `OPEN` |

## 7. Traceability

See [Traceability Matrix](11-traceability-matrix.md). No requirement in this document should be interpreted as implementation authorization. The complete specification remains subject to Manager review and explicit Project Owner approval.
