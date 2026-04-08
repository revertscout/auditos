# Artifact Registry

## Purpose

The artifact registry defines the canonical project artifacts, their ownership, and how they move through the pipeline.

## Core artifacts

| Artifact | Format | Producer | Consumer | Purpose |
| --- | --- | --- | --- | --- |
| `contest_truth.yaml` | YAML | truth engine | all downstream stages | canonical contest rules and truth sources |
| `protocol_model.yaml` | YAML | protocol model engine | scenario engine, report writer | protocol structure, actors, assets, privileges |
| `scenario_pack.yaml` | YAML | scenario library engine | tool runner, candidate escalation | invariant families and exploit archetypes |
| `audit_bundle.json` | JSON | normalizer / tool runner | candidate escalation, observability | normalized run metadata and raw evidence references |
| `vuln_ir.json` | JSON | candidate escalation | evidence gates, report renderer | canonical representation of one finding candidate |
| `submission_artifact.json` | JSON | report renderer | researcher | platform-ready payload and metadata |
| `submission_decision.yaml` | YAML | decision engine | researcher | explicit submit / hold / kill decision |
| `precision_dashboard.yaml` | YAML | metrics loop | researcher | quality trends and learning feedback |

## Artifact lifecycle

1. **Truth artifacts** define the contest boundary.
2. **Model artifacts** define protocol semantics and attack surfaces.
3. **Run artifacts** capture deterministic evidence and tool output.
4. **Candidate artifacts** represent hypotheses promoted into structured findings.
5. **Decision artifacts** record whether a candidate is safe to submit.
6. **Feedback artifacts** absorb judged outcomes back into the system.

## Registry requirements

Every material artifact must have:

- a stable artifact type
- a producer stage
- a creation timestamp
- a run identifier or contest identifier
- a source reference or evidence reference
- a checksum or immutable path when persisted to disk

## Naming guidance

The project should prefer stable, predictable names for canonical artifacts and per-run subdirectories for generated outputs.

Recommended layout for generated runs:

- `demo_run/artifacts/<run_id>/...`
- `demo_run/artifacts_normalized/<run_id>/...`

## Source of truth

The registry itself is authoritative for artifact semantics; file names alone are not.

## Sources

- User intake draft in chat, 2026-04-08
- `docs/run_observability.md`
