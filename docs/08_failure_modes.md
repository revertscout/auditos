# Failure Modes

## Purpose

Enumerate the main ways this system can fail so implementation can block them intentionally.

## Primary failure modes

1. **Truth drift**
   - contest README, clarification, and platform policy disagree
   - fix: explicit truth hierarchy and ambiguity flagging

2. **Scanner laundering**
   - weak tool output is promoted without protocol-specific corroboration
   - fix: evidence gates and root-cause requirement

3. **Severity inflation**
   - low/QA issues are repackaged as HM
   - fix: platform-fit gate and internal HM PoC rule

4. **Duplicate blindness**
   - same root cause submitted repeatedly as distinct findings
   - fix: duplicate taxonomy and root-cause normalization

5. **Known-issue collision**
   - finding conflicts with known issues, clarifications, or V12 lists
   - fix: contest truth engine must check known-issue surfaces first

6. **Non-reproducible evidence**
   - no exact commit, tool versions, block number, or config
   - fix: runtime contract and observability ledger

7. **Report drift**
   - final report says more than evidence proves
   - fix: render from IR, not from ad hoc prose

8. **Learning stagnation**
   - judged invalids do not improve future gating
   - fix: post-judging learning loop

## Sources

- User intake draft in chat, 2026-04-08
- `docs/run_observability.md`
- `docs/post_judging_learning_loop.md`
