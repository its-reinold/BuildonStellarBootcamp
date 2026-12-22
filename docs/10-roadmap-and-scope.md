# Roadmap and Scope

**Current workstream:** Phase 02 full documentation restructure  
**Current gate:** Documentation draft for Manager review  
**Smart-contract implementation:** `NOT_AUTHORIZED`

## 1. Current Phase State

The Project Owner has approved `OWNER_BASED` task ownership (`OD-OWNER-001`). This does not approve the full interface, storage schema, mutation authorization matrix, lifecycle rules, or implementation plan.

This branch restructures documentation only. No source code, tests, manifests, lockfiles, Makefiles, Wasm, repository settings, or deployment state may be changed.

## 2. Phase Gates

| Gate | Work | Exit condition |
| --- | --- | --- |
| G0 — Forensic baseline | Inspect repository and current implementation | Baseline and evidence limitations accepted by Manager |
| G1 — Text remediation | Improve README and source comments within a narrow allowlist | Phase 01 branch independently reviewed |
| G2 — Requirements reconstruction | Reconstruct requirements using the Owner-approved owner model | Requirements draft submitted |
| G2-DOC — Documentation restructure | Build complete navigable documentation set | Manager independently verifies documents, links, diagrams, and evidence |
| G2-OWNER — Product/specification approval | Resolve required decisions and approve full specification | Explicit Project Owner approval |
| G3 — Smart-contract implementation | Implement only approved interface, storage and authorization design | Separate implementation directive, code review, and tests |
| G4 — Test and build verification | Run authorized test/build/static checks | Reproducible toolchain evidence and test results |
| G5 — Wasm provenance | Reconcile/rebuild only under separate authorization | Source commit, build, and Wasm hash match |
| G6 — Testnet verification | Deploy/invoke only after separate explicit approval | Complete deployment and interaction evidence |
| G7 — Submission review | Compare to official bootcamp rubric | Rubric-backed compliance review |

G2-DOC does not automatically pass G2-OWNER. A complete document set is not approval of the technical specification.

## 3. Owner Decision Closure Gate

At minimum, resolve decisions OD-01 through OD-17 in [Decision Log](decisions/decision-log.md). Recommendations from GPT-01 or GPT Manager are advisory. The Project Owner retains final decision authority.

## 4. Implementation Gate

Smart-contract changes are blocked until:

1. all implementation-critical decisions are resolved;
2. the specification is internally consistent;
3. GPT Manager completes independent review;
4. the Project Owner explicitly approves the complete specification and implementation scope;
5. a separate execution directive defines code/test allowlists and baseline commits.

No code or test work is authorized by this documentation branch.

## 5. Build and Test Gate

After implementation authorization, add and wire tests only under a dedicated directive. Run verification using compatible recorded Rust/Soroban tools. Do not convert documentation checks into a program PASS.

## 6. Wasm and Deployment Gates

The existing `notes.wasm` interface mismatch must be resolved under a separate artifact task. Deployment requires separate Owner authorization, verified network target, artifact provenance, and evidence capture. This document does not authorize network operations.

## 7. Optional Product Components

Frontend, wallet integration, off-chain reminders, recurring schedules, notifications, and external automation are not present in the repository. They remain optional scope candidates and require explicit Owner confirmation before design/implementation.
