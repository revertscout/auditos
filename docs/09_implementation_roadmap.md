# Implementation Roadmap

## Phase 0: Documentation baseline

Deliverables:

- problem statement
- architecture docs
- truth hierarchy
- evidence gates
- runtime contract
- platform policies
- minimal schemas and examples

Exit criteria:

- enough documentation exists to implement without guessing artifact semantics

## Phase 1: Artifact contracts

Deliverables:

- JSON schema validation for core artifacts
- template validation
- minimal example fixtures

Exit criteria:

- `vuln_ir`, `audit_bundle`, and `submission_artifact` validate in CI

## Phase 2: Truth and model generation

Deliverables:

- contest truth ingestion
- protocol model generation
- scenario pack assembly

Exit criteria:

- a target can produce truth/model/scenario artifacts from source inputs

## Phase 3: Deterministic run pipeline

Deliverables:

- tool runners
- bundle normalization
- observability ledger

Exit criteria:

- the same target can be rerun with reproducible metadata

## Phase 4: Candidate escalation and gating

Deliverables:

- IR builder
- evidence gates
- duplicate / known-issue checks

Exit criteria:

- at least one strong candidate can be escalated and weak candidates are blocked

## Phase 5: Reporting and decisioning

Deliverables:

- report renderer
- platform policy integration
- submission decision engine

Exit criteria:

- platform-specific draft report and decision artifact generated from one candidate

## Phase 6: Learning loop

Deliverables:

- judged outcome ingestion
- taxonomy updates
- precision dashboard updates

Exit criteria:

- judged invalid / duplicate / valid outcomes feed back into future runs

## Remaining blockers before confident coding

- exact project-wide tool version pins are not yet set
- executable scripts are still placeholders
- `demo_run/` is not populated with a complete golden run

## Sources

- User intake draft in chat, 2026-04-08
- `docs/run_observability.md`
- `docs/post_judging_learning_loop.md`
