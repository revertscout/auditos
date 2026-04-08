# Run Observability

## Purpose

Every run must be inspectable after the fact. If a candidate cannot be traced back to an exact run context, it should not graduate to submission.

## Required run ledger fields

Each run must log:

- `run_id`
- timestamp start / end
- target repository URL
- target commit SHA
- contest identifier
- platform
- chain / network context
- block number or explicit `latest` marker
- random seed if any stochastic step exists
- tool versions
- tool commands
- config file hashes
- artifact outputs
- promoted candidates
- rejected candidates
- final decision summary

## Required evidence for reproducibility

For replaying a run, the ledger must preserve:

- exact commit
- exact tool versions
- exact config inputs
- exact block number or snapshot reference
- exact commands and flags
- exact output paths and checksums

## Logging levels

At minimum keep:

- `info`: stage transitions and artifact creation
- `debug`: command lines, durations, counts
- `trace`: optional deep tool tracing for investigation

Foundry supports deeper logging through `RUST_LOG` levels; this should be recorded when used.

## Rejected candidates

The system must log rejected candidates, including:

- candidate identifier
- rejection gate
- rejection reason taxonomy key
- supporting source references

This is required for post-judging learning and for preventing rediscovery loops.

## Sources

- User intake draft in chat, 2026-04-08
- `ref/foundry/docs/dev/debugging.md`
- `specs/runtime_env_contract.md`
