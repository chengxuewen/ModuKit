# Delivery-review team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead;
> there is no separate lead role. Members must be existing roles. Discipline follows
> `expert-panel-review`: freeze conclusions before the merge, never share drafts.

## Members
- code-reviewer
- evidence-critic

## Product
A merged verdict: per-finding severity plus evidence, with every unproven claim labelled.

## Flow (review -> challenge -> merge)
1. `code-reviewer` reads the diff and produces the five-axis verdict with evidence.
2. `evidence-critic` challenges each conclusion: anchored or speculation.
3. The lead merges, resolves conflicts, and records the outcome; disagreements that
   change scope go to `adjudication-walkthrough`.

## Size rule
- Small diff: one reviewer pass; the critic checks only Blocking findings.
- Risky diff (unsafe, FFI, wire, public API): both roles full pass, frozen separately.

## Forbidden
Do not edit during review. Do not merge a verdict that cites a gate which was not run.
