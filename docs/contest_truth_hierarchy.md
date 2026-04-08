# Contest Truth Hierarchy

## Purpose

This document defines source precedence when contest materials conflict.

## Global precedence order

1. **Contest-specific official specification**
   - current audit README, scope section, official contest page
2. **Contest-specific official clarifications that become binding**
   - sponsor answers reflected in official contest materials
3. **Platform-wide policy**
   - submission, validity, judging, duplicate, and proof rules
4. **Judged precedents**
   - prior platform outcomes used only to interpret ambiguous cases
5. **Internal heuristics**
   - local scenario libraries, researcher preferences, priors

## Platform nuance

### Code4rena

Use this order:

1. current audit repo README and scope
2. known issues list and contest updates in official repo / Discord-linked contest materials
3. Code4rena-wide submission policy
4. judged precedents
5. local heuristics

Special rule:

- V12 findings published for the audit are treated as known issues

### CodeHawks

Use this order:

1. official contest specification on CodeHawks
2. in-scope code
3. sponsor answers incorporated during the 48-hour kick-off period
4. CodeHawks-wide validity / submission rules
5. judged precedents
6. local heuristics

Special rule:

- after the 48-hour kick-off period, the official contest specification updated with sponsor answers becomes the ultimate standard for validity

### HackenProof

Use this order:

1. program scope and current bug bounty rules
2. current triage state logic and program instructions
3. HackenProof-wide report lifecycle rules
4. company-provided duplicate evidence
5. local heuristics

## Conflict handling

If two sources conflict and the higher-priority source is unambiguous, the lower-priority source must not override it.
If the higher-priority source is ambiguous, mark the issue as `truth_conflict` and require human review.

## Required artifact behavior

`contest_truth.yaml` must preserve:

- source citation
- source date
- priority rank used for the decision
- unresolved ambiguity flag when applicable

## Sources

- User intake draft in chat, 2026-04-08
- `https://docs.code4rena.com/competitions/submission-guidelines.md` (accessed 2026-04-08)
- `ref/codehawks-docs/hawks-auditors/how-to-determine-a-finding-validity.md`
- `https://docs.hackenproof.com/bug-bounty/reports-basics.md` (accessed 2026-04-08)
