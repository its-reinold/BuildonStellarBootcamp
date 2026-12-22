# Decision Register

**Status:** `DRAFT`

## Purpose

This directory records Project Owner decisions that affect product behavior, technical interfaces, data layout, authorization, deployment, or project scope.

## Decision Statuses

- `DECIDED`: explicit Project Owner decision is recorded with an identifier and date/source.
- `OPEN`: no Project Owner decision has been provided.
- `PROPOSED`: GPT-01/GPT Manager recommendation for Owner consideration.
- `DEFERRED`: decision deliberately postponed with the impacted scope recorded.
- `SUPERSEDED`: a later explicit decision replaced an earlier decision; preserve the history.

## Decision Record Fields

Each entry should include a stable ID, title, context, current source behavior, options, trade-offs, recommendation (if any), impact, evidence, status, and Owner approval record.

## Register

- [Decision Log](decision-log.md): includes `OD-OWNER-001` and open decisions `OD-01` through `OD-17`.

Only the Project Owner can mark a product decision `DECIDED`. A proposal, test matrix, or documentation statement is not Owner approval.
