# Task Lifecycle

**Status:** Current transition behavior is `SOURCE_VERIFIED`. Target lifecycle is `DRAFT`.

## 1. Current Status Values

The source uses three status symbols:

- `PENDING`: assigned at task creation.
- `DONE`: assigned by `complete_task` when the current ledger timestamp is less than or equal to the deadline.
- `EXPIRED`: assigned by `complete_task` when the current ledger timestamp is greater than the deadline.

## 2. Current Transition Behavior

```mermaid
stateDiagram-v2
    [*] --> PENDING: add_schedule / deadline > ledger timestamp
    PENDING --> DONE: complete_task / timestamp <= deadline
    PENDING --> EXPIRED: complete_task / timestamp > deadline
    DONE --> EXPIRED: repeated complete_task / timestamp > deadline
    EXPIRED --> DONE: repeated complete_task / timestamp <= deadline
```

The diagram reflects the literal current implementation. Creation rejects `deadline <= current timestamp`. The contract has no background task or autonomous expiration mechanism. A transition occurs only when the public function is invoked.

## 3. Target Lifecycle — Draft Only

```mermaid
stateDiagram-v2
    [*] --> PENDING: Create task / owner-based authorization target
    PENDING --> DONE: Completion accepted before/equal deadline [boundary OPEN]
    PENDING --> EXPIRED: Expiration triggered after deadline [actor OPEN]
    DONE --> DONE: Repeat completion [terminal/idempotent policy OPEN]
    EXPIRED --> EXPIRED: Repeat expiry [terminal policy OPEN]
    DONE --> EXPIRED: [OPEN: current code permits recalculation]
```

This draft shows candidate terminal states but does not decide the exact deadline equality or trigger authority. It must not be implemented until `OD-08`, `OD-09`, and `OD-10` are resolved.

## 4. Transition Triggers

| Transition | Current trigger | Target question |
| --- | --- | --- |
| Create → `PENDING` | `add_schedule` call | Owner address must be associated; auth pattern open |
| `PENDING` → `DONE` | `complete_task` called when timestamp <= deadline | Who may complete? Is equality on time? |
| `PENDING` → `EXPIRED` | `complete_task` called after deadline | Owner call, anyone/keeper call, or another model? |
| Repeat completion | Every `complete_task` recalculates status | Is terminal state/idempotency required? |

A smart contract does not run on its own when a deadline passes. Any status update requires a transaction or other explicitly defined read-time derivation.

## 5. Invariants and Edge Cases to Approve

1. Task ID must resolve to no more than one record under the selected identity namespace.
2. A task's owner must remain associated with the record unless transfer is explicitly supported.
3. Only authorized actors may make owner-restricted state changes.
4. Before/equal/after-deadline outcomes must be deterministic.
5. Repeated completion must follow one defined policy.
6. Expiration must not be described as automatic unless a real trigger mechanism is specified.
7. Missing records must follow a defined error or optional-result policy.
8. Deletion, transfer, and listing must preserve primary-record and index consistency.

## 6. Open Decisions

- `OD-08`: deadline equality.
- `OD-09`: expiration authority and trigger.
- `OD-10`: repeated completion and terminal-state policy.
- `OD-11`: missing-task semantics.
- `OD-13`: storage TTL and retention.
- `OD-16`: timestamp semantics and acceptable deadline range.

See [Business Rules](03-business-rules.md) and [Decision Log](decisions/decision-log.md).
