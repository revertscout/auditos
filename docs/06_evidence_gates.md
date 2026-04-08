# Evidence Gates

## Purpose

Evidence gates prevent weak, policy-conflicting, or non-reproducible candidates from reaching submission.

## Gate order

### Gate 0: Structural completeness

The candidate must have:

- clear title
- broken property
- root cause
- attack path
- code locations
- severity hypothesis
- confidence
- at least one evidence reference

### Gate 1: Contest truth consistency

Block the candidate if it:

- conflicts with known issues
- contradicts clarifications or contest scope
- depends on out-of-scope assumptions
- ignores platform-specific validity rules

### Gate 2: Exploit coherence

The candidate must show a coherent chain from preconditions to harmful outcome.

### Gate 3: Evidence sufficiency

Minimum draft evidence:

- precise locations
- broken property
- coherent exploit path
- impact tied to protocol logic
- PoC plan or draft

### Gate 4: Reproducibility

Minimum submit evidence:

- runnable PoC, invariant failure, or deterministic trace-backed proof
- exact run metadata
- stable commit and configuration references

### Gate 5: Platform fit

The report must be compatible with the target platform's format and burden-of-proof expectations.

### Gate 6: Decision

Emit one of:

- `submit`
- `hold`
- `kill`

## Automatic blockers

A candidate must be blocked if any of the following hold:

- missing `broken_property`
- missing `evidence_refs`
- incoherent exploit path
- unresolved conflict with contest truth
- scanner signal without corroboration
- severity inflation
- missing PoC where platform or internal policy requires it
- high duplicate risk without differentiation by root cause

## Internal high-bar rule for v0.1

Do not submit High or Medium severity externally without a runnable PoC, even if a platform may occasionally tolerate weaker proof.

## Sources

- User intake draft in chat, 2026-04-08
- `specs/artifact_minimum_bar.md`
- `specs/submission_bar.md`
- `https://docs.code4rena.com/competitions/submission-guidelines.md` (accessed 2026-04-08)
- `ref/codehawks-docs/hawks-auditors/how-to-determine-a-finding-validity.md`
- `ref/codehawks-docs/hawks-auditors/how-to-write-and-submit-a-finding.md`
