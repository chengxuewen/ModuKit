# Agent-infrastructure team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead;
> there is no separate lead role. Members must be existing roles.

## Members
- agent-infra
- code-reviewer
- evidence-critic

## Product
`agents sync` / `agents check` green plus negative-case evidence, with the generator and
memory mechanics unchanged in shape.

## Flow (change -> idempotence -> negatives -> merge)
1. `agent-infra` makes the generator, gate, rule or skill change.
2. `agent-infra` proves idempotence: a second `agents sync` changes nothing.
3. `agent-infra` proves a negative: plant the drift the new gate should catch, observe red,
   restore.
4. `code-reviewer` gives the five-axis verdict; `evidence-critic` challenges the claims.
5. The maintainer merges; the lead does not self-approve.

## Forbidden
Do not hand-edit a generated layer. Do not add a gate without its planted red.
