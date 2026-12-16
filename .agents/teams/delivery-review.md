# Delivery-review team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead;
> there is no separate lead role. Members must be existing roles. Discipline follows
> `expert-panel-review`: freeze conclusions before the merge, never share drafts.

## Members
- code-reviewer
- evidence-critic

## Scenario mounts (1-2, chosen per change)
Pick the mount(s) that match the delivery surface; they are lenses on the review, not
new permanent members. Allowed mounts: `rust-core` (crate contract), `contract-keeper`
(contract/wire/bindings), `build-ci` (build/gates not weakened), `release-captain`
(pin/version/push), `agent-infra` (governance tree and generator).

## Product
A merged verdict: per-finding severity plus evidence, with every unproven claim labelled.

## Flow (announce -> independent -> challenge -> merge)
1. Announce the lineup and the scenario mount(s) chosen for this change.
2. Each member forms an independent conclusion first; no re-delegation to another
   reviewer or role, and drafts are not shared before all conclusions are frozen.
3. `code-reviewer` reads the diff and produces the five-axis verdict with evidence;
   `evidence-critic` challenges each conclusion: anchored or speculation.
4. The lead merges the verdict, resolves conflicts and records the outcome;
   disagreements that change scope go to `adjudication-walkthrough`. The lead merges
   but does not review its own change.

## Size rule
- Small diff: one reviewer pass; the critic checks only Blocking findings.
- Risky diff (unsafe, FFI, wire, public API): both roles plus matching scenario mount(s)
  full pass, frozen separately.

## Forbidden
Do not edit during review. Do not re-delegate a review to another reviewer. Do not
merge a verdict that cites a gate which was not run. Do not let the lead self-approve.
