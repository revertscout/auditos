# specpunk notes — 2026-04-08

## Observed issues while dogfooding on `auditos`

### 1. `punk/README.md` is out of sync with the live CLI

- README advertises:
  - `plan`
  - `check`
  - `receipt`
  - `config`
- Live binary exposes:
  - `go`
  - `start`
  - `plot`
  - `cut`
  - `gate`
  - `status`
  - `inspect`
  - `vcs`

### 2. `punk start` fails late on non-git workspaces

Observed failure:

`punk: phase drafter request: codex drafter failed: Not inside a trusted directory and --skip-git-repo-check was not specified.`

Current problem:

- `punk status` and `punk inspect project` work
- `punk start` fails only after entering the drafter path
- the user does not get an early, actionable preflight warning

### Suggested improvements

1. Add a preflight trust check before invoking the drafter.
2. Return a dedicated error class for trust / git readiness failure.
3. Print one recovery path, for example:
   - initialize git
   - trust the repo
   - or run a no-drafter/manual mode
4. Keep `README.md` aligned with the real binary surface on every CLI release.

## Why this matters for `auditos`

`auditos` currently lives in a plain local directory, so `punk` can inspect it but cannot yet drive the full drafting path without repo trust setup.
