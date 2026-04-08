# Artifact Minimum Bar

## Purpose

Define the minimum content required before an artifact is considered usable by downstream stages.

## `contest_truth.yaml`

Minimum bar:

- scope defined
- known issues listed or explicitly empty
- clarification section present
- platform constraints present
- truth hierarchy note present

## `protocol_model.yaml`

Minimum bar:

- actors
- assets / liabilities
- privileged roles
- value flow
- external dependencies

## `scenario_pack.yaml`

Minimum bar:

- at least one invariant family
- at least one exploit archetype
- expected evidence types
- priority rationale

## `audit_bundle.json`

Minimum bar:

- target metadata
- repo commit
- tool versions
- artifact registry entries
- run summary

## `vuln_ir.json`

Minimum bar:

- all required fields from `specs/vuln_ir_required_fields.md`
- evidence references
- coherent attack path
- explicit platform fit assessment

## `submission_artifact.json`

Minimum bar:

- platform
- submission type
- title
- summary
- impact
- repro steps
- evidence refs
- classification

## Sources

- User intake draft in chat, 2026-04-08
- `specs/vuln_ir_required_fields.md`
