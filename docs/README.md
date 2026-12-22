# Documentation Index

**Document status:** `DRAFT`  
**Project:** Stellar Scheduler DApp  
**Specification approval:** `NOT_APPROVED`

## Purpose

This directory is the canonical technical documentation set for the repository. It separates facts observed in the current source from Owner-approved product decisions, proposals, open decisions, and verification evidence.

## Status and Evidence Conventions

| Label | Meaning |
| --- | --- |
| `IMPLEMENTED_VERIFIED` | Directly confirmed in the referenced repository source or configuration at a recorded commit. This is source verification, not proof of successful runtime behavior. |
| `IMPLEMENTED_UNVERIFIED` | Source or artifact is present, but its execution, provenance, or operational behavior has not been verified. |
| `OWNER_DECIDED` | Explicit Project Owner decision. The decision ID must be cited. |
| `SPECIFIED` | Written requirement; implementation is not implied. |
| `PROPOSED` | Design recommendation awaiting Owner approval. |
| `OPEN` | Product or technical decision has not been made. |
| `DEFERRED` | Deliberately postponed; not part of the current gate. |
| `OUT_OF_SCOPE` | Excluded from the current project scope. |
| `NOT_VERIFIED` | Evidence is not available or has not been independently checked. |
| `NOT_RUN` | A command or test was not executed. |
| `BLOCKED` | An environment, dependency, or decision prevents verification or progress. |

Evidence classes used in these documents are `SOURCE_VERIFIED`, `OWNER_DECIDED`, `OFFICIAL_REFERENCE`, `TEST_VERIFIED`, `UNVERIFIED`, and `PROPOSED`.

## Document Map

| Order | Document | Description |
| --- | --- | --- |
| 1 | [Project Overview](01-project-overview.md) | Problem statement, objectives, actors, scope, and constraints |
| 2 | [Requirements](02-requirements.md) | Functional and non-functional requirements with acceptance criteria |
| 3 | [Business Rules](03-business-rules.md) | Owner model, task identity, lifecycle, and unresolved policies |
| 4 | [System Architecture](04-system-architecture.md) | Current repository architecture and proposed owner-based target |
| 5 | [Smart Contract Specification](05-smart-contract-specification.md) | Current contract API, data model, storage keys, and authorization matrix |
| 6 | [Task Lifecycle](06-task-lifecycle.md) | Current behavior and draft lifecycle |
| 7 | [Testing Strategy](07-testing-strategy.md) | Test inventory, methodology, and proposed regression matrix |
| 8 | [Build and Verification](08-build-and-verification.md) | Dependency constraints, commands, and evidence status |
| 9 | [Deployment and Testnet Evidence](09-deployment-and-testnet-evidence.md) | Deployment evidence requirements and current status |
| 10 | [Roadmap and Scope](10-roadmap-and-scope.md) | Phase gates, exclusions, and future work |
| 11 | [Traceability Matrix](11-traceability-matrix.md) | Requirement, rule, contract, test, and evidence relationships |
| 12 | [Glossary](12-glossary.md) | Definitions and terminology |
| — | [Decision Register](decisions/README.md) | Decision-record conventions |
| — | [Decision Log](decisions/decision-log.md) | Approved ownership decision and open product decisions |

## How to Read This Specification

- The current source behavior is descriptive. It does not establish that the behavior is the desired product policy.
- `OWNER_DECIDED` applies only to decisions explicitly made by the Project Owner. It must not be extended to adjacent implementation details.
- `PROPOSED` options are analysis and recommendations, not instructions to implement.
- `OPEN` decisions must remain open until the Project Owner responds.
- A planned acceptance criterion or test case is not evidence that the feature exists or passes.

## Current Approval State

- Task ownership model: `OWNER_DECIDED` — `OWNER_BASED` (`OD-OWNER-001`).
- Exact Rust function signatures, key schema, task-ID namespace, access matrix, transfer/listing features, and lifecycle policies: `OPEN` or `PROPOSED`.
- Complete specification: `DRAFT_NOT_APPROVED`.
- Smart-contract implementation: `NOT_AUTHORIZED` until the Manager review and explicit Project Owner approval gate is complete.

## Source of Truth

The source baseline for current-state descriptions is the Phase 01 branch commit:

`5b3bed1247844ea79227089c73b313e0a202a132`

Repository: [its-reinold/BuildonStellarBootcamp](https://github.com/its-reinold/BuildonStellarBootcamp). The commit SHA and file blob identities are recorded in the execution report. Any later change to source must trigger a documentation revalidation.
