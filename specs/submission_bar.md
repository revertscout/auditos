# Submission Bar

## Purpose

Define when a candidate may move from internal research artifact to external submission candidate.

## Universal requirements

A candidate is submission-eligible only if it has:

- passed evidence gates
- no unresolved truth conflict
- no unresolved known-issue conflict
- reproducible evidence
- platform-compatible structure
- severity and confidence that match the evidence strength

## Internal HM rule

For v0.1, do not submit High or Medium severity candidates externally without a runnable PoC.

## Platform-specific rules

### Code4rena

- HM findings must be submitted individually
- low and governance findings belong in one QA report
- Solidity/EVM HM findings require a runnable coded PoC unless the audit README says otherwise
- V12 findings and duplicates are known-issue collisions and ineligible for awards
- editing/withdrawal window is 2 hours after submission

### CodeHawks

- HM findings should be submitted individually
- lows should be consolidated
- vague generalities are invalid
- sufficient detail and proof are mandatory
- more than 85% invalid findings disqualifies the participant

### HackenProof

- submission must be evidence-rich enough to survive triage
- if triage requests more info and no answer arrives within 15 days, the report may close as `Not Applicable`
- duplicates may include cross-platform prior reports if the company provides evidence

## Hold conditions

Emit `hold` instead of `submit` when:

- the issue looks real but proof is incomplete
- duplicate risk is high and not resolved
- truth hierarchy has unresolved ambiguity
- severity appears right but exploit path is under-developed

## Kill conditions

Emit `kill` when:

- the issue is contradicted by contest truth
- the issue is already known
- evidence cannot support the claim
- the report would predictably violate platform rules

## Sources

- User intake draft in chat, 2026-04-08
- `https://docs.code4rena.com/competitions/submission-guidelines.md` (accessed 2026-04-08)
- `ref/codehawks-docs/hawks-auditors/how-to-determine-a-finding-validity.md`
- `ref/codehawks-docs/judging/disqualification-criteria.md`
- `ref/codehawks-docs/hawks-auditors/how-to-write-and-submit-a-finding.md`
- `https://docs.hackenproof.com/bug-bounty/reports-basics.md` (accessed 2026-04-08)
