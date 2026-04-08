# Metrics and Feedback

## Purpose

Metrics exist to improve precision, not to maximize raw submission count.

## Core metrics

Track at least:

- candidates promoted to `vuln_ir`
- candidates killed by gate
- submit / hold / kill counts
- judged valid rate
- judged duplicate rate
- judged known-issue rate
- invalid reason distribution
- average time from candidate to decision
- runnable PoC rate for HM candidates

## Precision dashboard

`precision_dashboard.yaml` should record metrics by:

- contest
- platform
- run
- scenario family
- invariant class
- tool source

## Feedback usage

Metrics must feed back into:

- scenario prioritization
- invalid reason taxonomy
- duplicate taxonomy
- platform-specific gating thresholds

## Anti-metrics

Do **not** optimize for:

- total submission volume
- raw scanner hit count
- report length
- time spent without judged signal

## Sources

- User intake draft in chat, 2026-04-08
- `templates/precision_dashboard.yaml`
- `docs/post_judging_learning_loop.md`
