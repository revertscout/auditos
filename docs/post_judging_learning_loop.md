# Post-Judging Learning Loop

## Purpose

Judged outcomes are the highest-signal feedback available. The system must convert them into improved future precision.

## Inputs

For each judged outcome, record:

- platform
- contest
- submission identifier
- final disposition: valid, duplicate, known issue, insufficient proof, invalid, spam, etc.
- final severity if accepted
- judge rationale or triage rationale
- whether a PoC existed
- whether the finding conflicted with known issues or clarifications

## Mandatory updates after judging

Update all of the following when relevant:

1. `base_skeleton/memory/invalid_reason_taxonomy.md`
2. duplicate taxonomy
3. `docs/05_scenario_library.md` assumptions and scenario priorities
4. `templates/precision_dashboard.yaml`
5. platform policy overrides when a judged precedent clarifies ambiguity

## Learning outcomes

Each judged result should answer one or more of:

- Was the root-cause framing wrong?
- Was the broken property underspecified?
- Was proof insufficient for the severity claimed?
- Did platform policy reject a category we treated as submit-worthy?
- Did duplicate logic fail to normalize the root cause?

## Hard rule

A judged invalid or duplicate must produce either:

- a new taxonomy entry,
- a stronger gate, or
- a documented reason why no process change is needed.

## Sources

- User intake draft in chat, 2026-04-08
- `docs/07_metrics_and_feedback.md`
- `base_skeleton/memory/invalid_reason_taxonomy.md`
