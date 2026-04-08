# auditos agent notes

## GitHub account routing

- This repo is bound to the `revertscout` GitHub identity.
- Git remote already points to `git@github.com-rs:revertscout/auditos.git`.
- For GitHub API or `gh` operations in this repo, always use:
 - For GitHub API or `gh` operations in this repo, always use:

```bash
./tools/gh-rs ...
```

- Never use plain `gh` in this repo.
- To create the canonical public repo for the current workspace, use:

```bash
./tools/create-public-github-repo
```

- If `./tools/gh-rs` reports missing auth, authenticate that profile once and keep using the wrapper.

## Rust workspace

- Main code lives in `crates/`
- Supporting docs/specs live in `docs/`, `specs/`, `templates/`, `examples/`, `base_skeleton/`

## Current architecture

- `auditos-contract` — machine contracts and JSON envelope types
- `auditos-core` — domain commands and validation logic
- `auditos-fs` — concrete filesystem backend implementations
- `auditos-cli` — thin CLI adapter
