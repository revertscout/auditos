Use existing architecture and naming before introducing new abstractions.

Prefer additive changes over rewrites.

Keep slices bounded:
- 1-3 files when possible
- one diff, one purpose

Prefer existing helpers, modules, and interfaces before creating new ones.

For behavior changes:
- preserve schemas unless acceptance explicitly changes them
- no silent broad refactors

For tests:
- prefer focused tests near changed behavior
- no change without verification

Fail closed instead of guessing.
