# Runtime Environment Contract

## Purpose

Define what counts as a reproducible run and which environment facts must be fixed or recorded.

## Hard requirements for a reproducible run

A run is reproducible only if all of the following are known:

- target repository URL
- exact commit SHA
- exact chain / network context
- exact block number or explicit snapshot identifier when chain state matters
- exact tool versions used
- exact commands and flags used
- exact config files and hashes
- exact artifact output paths

## Toolchain requirements

The project assumes these tool families:

- Foundry for tests / PoCs
- Slither for static analysis
- Aderyn for static analysis

## Version policy

### Current v0.1 status

Project-wide exact semver pins are **not finalized yet**.

Reason:

- the current environment does not have `forge`, `slither`, or `aderyn` installed
- no project bootstrap script or lockfile exists yet

### Until exact pins are introduced

Use this rule:

- each run must record exact versions for all tool binaries it used
- reruns are comparable only when the exact versions match
- if versions differ, produce a new `run_id` and treat outputs as non-comparable across runs

## Required environment variables

Minimum expected variables:

- `TARGET_REPO_URL`
- `TARGET_COMMIT_SHA`
- `TARGET_PLATFORM`
- `TARGET_CONTEST_ID`
- `TARGET_CHAIN_ID`
- `TARGET_BLOCK_NUMBER`
- `RUN_ID`
- `OUTPUT_DIR`

Optional but commonly needed:

- `RPC_URL`
- `FOUNDRY_PROFILE`
- `SLITHER_CONFIG`
- `ADERYN_CONFIG`
- `RUST_LOG`

## Reproducibility classes

- `reproducible`: exact versions, exact commit, exact config, exact block
- `bounded`: exact commit and config exist, but environment pinning is incomplete
- `exploratory`: one or more critical environment facts are missing

Only `reproducible` runs should be allowed to support external HM submissions.

## Sources

- User intake draft in chat, 2026-04-08
- `ref/foundry/docs/dev/debugging.md`
- `ref/slither/docs/src/Usage.md`
- `ref/aderyn/README.md`
