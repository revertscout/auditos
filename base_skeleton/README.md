# Base Skeleton

This directory contains the minimum project assets required to bootstrap `auditos`.

## Included baseline artifacts

- `config/`: environment and toolchain expectations
- `examples/`: minimal valid examples for schemas and report artifacts
- `memory/`: taxonomies and learning structures that evolve after judging
- `policies/`: normalized platform rules used by gating and rendering logic
- `schemas/`: machine-readable contracts for core JSON artifacts
- `templates/`: report templates for platform-specific rendering

## Status

This is a `v0.1` documentation-first baseline.

The following are intentionally **not implemented yet**:

- executable scripts in `scripts/`
- complete happy-path demo in `demo_run/`
- production-ready validation CLI
- full scenario scoring engine

## Next coding targets

1. Implement schema validation for `vuln_ir`, `audit_bundle`, and `submission_artifact`.
2. Implement contest truth ingestion and normalization.
3. Implement deterministic tool runners and run ledger persistence.
4. Implement report rendering from platform policies and templates.
