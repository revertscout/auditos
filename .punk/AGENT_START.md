# Agent start

Project id: `auditos`

## Project onboarding

Use:

```bash
punk init --project auditos --verify
```

If the project is already bootstrapped, this is safe to rerun.

## GitHub safety rule

For GitHub API operations in this repo, use:

```bash
./tools/gh-rs ...
```

Do not use plain `gh`.

To create the canonical public remote for this workspace, use:

```bash
./tools/create-public-github-repo
```

## Default rule

If the user gives only a plain goal in chat, treat it as input to punk automation. Do not ask the user to spell out the `punk` command first.

## Preferred work intake

Run the autonomous lane with staged fallback prepared:

```bash
punk go --fallback-staged "<goal>"
```

## Staged alternative

If the user explicitly wants manual review between stages, use:

```bash
punk start "<goal>"
punk plot approve <contract_id>
punk cut run <contract_id>
```
