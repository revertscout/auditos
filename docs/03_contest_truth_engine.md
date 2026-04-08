# Contest Truth Engine

## Purpose

The contest truth engine turns contest materials into a single canonical truth artifact that downstream stages must obey.

## Inputs

The truth engine may ingest:

- contest README and scope definition
- known issues
- sponsor clarifications
- platform-wide submission and judging rules
- judged precedents when they clarify ambiguous platform behavior

## Output

`contest_truth.yaml` must contain at least:

- contest metadata
- in-scope / out-of-scope boundary
- known issues
- clarification log
- proof requirements
- platform constraints
- truth hierarchy notes
- ambiguity flags

## Conflict resolution

All conflicts must be resolved according to `docs/contest_truth_hierarchy.md`.

The engine must never silently merge contradictory claims.
When a contradiction exists, the output must either:

- resolve it with a cited higher-priority source, or
- mark it as an explicit ambiguity requiring human review

## Platform-specific nuance

### Code4rena

- audit repo README and known issues are binding contest inputs
- V12 findings shared through the repo are treated as known issues

### CodeHawks

- the official contest specification and in-scope code govern validity
- after the 48-hour kick-off period, sponsor answers reflected in the official contest specification become the ultimate standard for validity

### HackenProof

- program scope and triage states matter more than contest-style ranking logic
- duplicate status may depend on cross-platform evidence provided by the company

## Exit criteria

`contest_truth.yaml` is complete when downstream stages can answer:

- what is in scope?
- what is already known?
- what proof standard applies?
- what platform rules constrain the report?
- which ambiguities remain unresolved?

## Sources

- User intake draft in chat, 2026-04-08
- `docs/contest_truth_hierarchy.md`
- `https://docs.code4rena.com/competitions/submission-guidelines.md` (accessed 2026-04-08)
- `ref/codehawks-docs/hawks-auditors/how-to-determine-a-finding-validity.md`
- `https://docs.hackenproof.com/bug-bounty/reports-basics.md` (accessed 2026-04-08)
