# Vulnerability IR Required Fields

## Purpose

`vuln_ir` is the canonical machine-readable representation of one candidate finding before it is rendered into a platform-specific report.

## Required fields

| Field | Type | Purpose |
| --- | --- | --- |
| `candidate_id` | string | stable identifier for the candidate |
| `title` | string | concise finding title |
| `broken_property` | string | exact protocol property violated |
| `invariant_class` | string | normalized invariant family |
| `root_cause` | string | causal explanation in code / design terms |
| `attack_path` | string[] | ordered exploit chain |
| `preconditions` | string[] | conditions required for exploitation |
| `assumption_set` | string[] | explicit assumptions that evidence depends on |
| `contracts` | string[] | touched contracts |
| `functions` | string[] | touched functions or selectors |
| `severity_hypothesis` | string | internal severity guess |
| `confidence` | string | evidence strength: low / medium / high |
| `evidence_refs` | string[] | references to traces, reports, tests, line ranges, artifacts |
| `poc_status` | string | none / planned / partial / runnable |
| `duplicate_risk` | string | low / medium / high |
| `known_issue_risk` | string | low / medium / high |
| `platform_fit` | object | per-platform submit-worthiness |

## Semantic requirements

- `broken_property` must describe a protocol property, not just a code smell.
- `root_cause` must identify the actual failure mechanism.
- `attack_path` must be executable as a sequence, not a vague summary.
- `evidence_refs` must point to concrete artifacts.
- `platform_fit` must say whether the candidate is fit, weak, or blocked for each supported platform.

## Optional but recommended fields

- `impact_summary`
- `notes`
- `report_refs`
- `decision_override_reason`

## Sources

- User intake draft in chat, 2026-04-08
- `base_skeleton/schemas/vuln_ir.schema.json`
