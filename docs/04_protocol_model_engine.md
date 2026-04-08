# Protocol Model Engine

## Purpose

The protocol model engine transforms source code and contest truth into a structured representation of how the protocol is supposed to work and fail.

## Required model dimensions

`protocol_model.yaml` must model:

- protocol type
- assets and liabilities
- actors and roles
- privileged operations
- value entry and exit points
- accounting surfaces
- oracle and pricing surfaces
- trust boundaries
- external dependencies
- control-plane dependencies

## Modeling principles

- prefer protocol semantics over directory structure
- keep economic and control-plane risks explicit
- separate assumptions from observed facts
- preserve uncertainty instead of flattening it away

## Output quality bar

A useful protocol model must make it possible to answer:

- who can move value?
- who can change rules?
- what assumptions make the system safe?
- what external systems can invalidate those assumptions?
- which state transitions should never be reachable?

## Consumer relationship

The scenario library uses the protocol model to prioritize invariant families and exploit archetypes.
The evidence gates use it to validate whether impact claims are coherent with real protocol mechanics.

## Sources

- User intake draft in chat, 2026-04-08
- `templates/protocol_model.yaml`
- `templates/invariant_catalog.yaml`
