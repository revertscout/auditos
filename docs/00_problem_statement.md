# Problem Statement

## Goal

`auditos` exists to help a solo or small-team smart contract researcher turn a raw contest target into a **valid, evidenced, reproducible submission candidate**.

Target function:

`candidate -> evidence -> runnable PoC -> valid finding -> paid finding`

## Primary user

The primary user is a solo or small-team Web3 smart contract researcher operating on:

- Code4rena
- Cyfrin CodeHawks
- HackenProof
- similar EVM-focused contest or bounty platforms

## MVP outputs

The minimum useful output set is:

- `contest_truth.yaml`
- `protocol_model.yaml`
- `scenario_pack.yaml`
- `audit_bundle.json`
- `vuln_ir.json`
- platform-specific draft report
- `submission_decision.yaml`

## In scope for v0.1

- EVM / Solidity targets only
- contest truth normalization
- protocol modeling for economic, state-machine, and control-plane risk
- deterministic tool output collection
- candidate gating based on evidence and platform-fit
- draft report rendering
- explicit `submit | hold | kill` decision output

## Explicitly out of scope for v1

- auto-submit to any platform
- fully autonomous auditing without human review
- non-EVM targets
- multi-user SaaS productization
- KYC / payout workflow automation
- full off-chain penetration testing

## Success criteria

The MVP is successful when it can process at least one real or judged EVM target and produce all MVP outputs while blocking weak or policy-conflicting candidates.

## Non-goals

The system is not meant to replace researcher judgment. It is meant to increase precision, reproducibility, and submission quality.

## Sources

- User intake draft in chat, 2026-04-08
- `docs/contest_truth_hierarchy.md`
- `specs/submission_bar.md`
