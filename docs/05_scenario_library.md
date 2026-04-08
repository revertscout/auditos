# Scenario Library

## Purpose

The scenario library is the bridge between protocol semantics and concrete attack hypotheses.

## Output

`scenario_pack.yaml` must contain:

- invariant families
- exploit archetypes
- preconditions
- expected evidence types
- priority scores
- scenario-specific blockers

## Scenario families to prioritize in v0.1

- accounting / insolvency drift
- unauthorized privilege use
- broken state transitions
- stale or manipulable oracle usage
- grief / denial of service with protocol-level impact
- control-plane capture or unsafe admin power
- unsafe assumptions around integrations and callbacks

## Generation rules

- scenarios must reference concrete system properties
- scenarios must encode why the issue would matter economically or operationally
- scenarios must define what evidence would be sufficient to escalate a candidate
- scenarios must not be copied from generic scanner output without protocol adaptation

## Learning loop

The scenario library is expected to evolve after judged outcomes, especially for:

- repeated invalid patterns
- repeated duplicate patterns
- platform-specific acceptance behavior

## Sources

- User intake draft in chat, 2026-04-08
- `templates/scenario_pack.yaml`
- `docs/post_judging_learning_loop.md`
