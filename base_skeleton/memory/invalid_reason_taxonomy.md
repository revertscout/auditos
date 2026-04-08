# Invalid Reason Taxonomy

## Purpose

Normalize why candidates or submissions failed so the learning loop can improve future precision.

## Baseline taxonomy

- `truth_conflict`: contradicts scope, known issue, or clarification
- `out_of_scope`: issue exists outside accepted contest boundary
- `vague_generality`: claim is too abstract to validate
- `scanner_only_signal`: no protocol-specific corroboration
- `insufficient_proof`: judge / triager would need to do substantial extra work
- `non_reproducible`: proof cannot be replayed deterministically
- `severity_inflation`: evidence does not support claimed severity
- `duplicate_root_cause`: same root cause as another report
- `known_issue_collision`: already disclosed or explicitly known
- `platform_format_failure`: report structure violates platform expectations
- `no_protocol_impact`: issue does not create meaningful security or protocol harm
- `admin_only_assumption`: depends on privileged misuse outside contest acceptance

## Maintenance rule

Every judged invalid should map to at least one taxonomy key. If none fit, add a new taxonomy entry and document why.
