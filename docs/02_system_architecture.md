# System Architecture

## Design goal

Keep the system deterministic where possible, explicit where not, and human-reviewable at every irreversible decision point.

## Main components

1. **Contest Truth Engine**
   - ingests README, scope, known issues, clarifications, and platform rules
   - produces `contest_truth.yaml`

2. **Protocol Model Engine**
   - models actors, assets, trust boundaries, value flow, and privileged control surfaces
   - produces `protocol_model.yaml`

3. **Scenario Library Engine**
   - maps protocol model + invariant families into prioritized scenarios
   - produces `scenario_pack.yaml`

4. **Deterministic Tool Runner**
   - executes static analysis and reproducible probes
   - produces raw artifacts and normalized run metadata

5. **Bundle Normalizer**
   - normalizes tool outputs into `audit_bundle.json`

6. **Candidate Escalation Layer**
   - promotes strong hypotheses into `vuln_ir.json`

7. **Evidence Gates**
   - validates structural completeness, truth consistency, exploit coherence, reproducibility, and platform fit

8. **Report Renderer**
   - converts `vuln_ir` into platform-specific drafts

9. **Decision Engine**
   - emits `submission_decision.yaml`

10. **Learning Loop**
    - updates invalid taxonomy, duplicate taxonomy, scenario library, and metrics from judged outcomes

## Control principles

- structured data over unstructured notes
- reproducible runs over ad hoc tool usage
- explicit conflicts instead of silent override
- one candidate, one canonical IR
- platform-specific rendering after platform-agnostic analysis

## Human review points

Human review is mandatory before:

- promoting a weak hypothesis to `vuln_ir`
- finalizing a report for submission
- overriding a truth conflict
- accepting a non-runnable HM submission candidate

## Sources

- User intake draft in chat, 2026-04-08
- `docs/03_contest_truth_engine.md`
- `docs/04_protocol_model_engine.md`
- `docs/06_evidence_gates.md`
