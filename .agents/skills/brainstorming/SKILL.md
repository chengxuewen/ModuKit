---
name: brainstorming
origin: vendored
source: "OpenDIADS @ 3143a58 (Apache-2.0); mechanism from obra/superpowers (MIT), trimmed for ModuKit"
license: "MIT (upstream) / Apache-2.0 (donor)"
description: "Pre-build discovery for a feature or component: read the project first, ask one question at a time that changes what gets built, present approaches, and get a written design approved before any implementation. Use when a non-trivial request leaves the what/why open. Not for debugging, refactors or ops (think-before-act); not for task slicing (planning-and-task-breakdown)."
---

# brainstorming - Discovery before build

> Understand what the partner actually wants, and why, before anything is
> built. Trimmed port: the discovery, approach choice and design-approval gate
> are kept; the donor's long dialogue scripts, UI mockup rounds and separate
> `DESIGN.md` file are not.

## When to use

- A feature, component or behavior change where the what/why is still open.
- A request that sounds simple but hides a choice that would change the build.

Not for: debugging, refactors, config/ops work (use `think-before-act`), or
turning an agreed spec into slices (use `planning-and-task-breakdown`).

## Step 0 - Look before you ask

Read what the request points at: the files, the spec, the current behavior, the
earlier conversation. Never ask what the repository already answers, and never
reopen a decision that is already recorded.

## Step 1 - The first message

Move the work forward; do not open with process talk.

- **The request already says what they want**: echo it in your own words (what,
  for whom, why), add what you found that bears on it, and name any constraint,
  conflict or cheaper path they may not have seen. End with one line inviting
  corrections.
- **It does not**: ask one open question, in their own terms, about the biggest
  unsettled thing; say what the answer would change. If the choices can be
  named, sketch them concretely with trade-offs and your pick.

If nothing is open - one sensible way - put the short design in that same
message and ask for approval.

## Step 2 - One question at a time

Ask only when the answer changes what gets built and neither the request nor
the project answers it. Otherwise state your call and reason as a proposal they
can correct.

Alternate playback and questions: as soon as you understand one part, describe
it back in a short chunk (what it is for, how it behaves), then return to the
next question. Only what they said goes in as theirs; everything you filled in
is labelled as your proposal.

## Step 3 - Size the work

| Size | Design |
|---|---|
| Small change | a short design: what you covered together, one line per point |
| Project | the full written design below |

If it grows mid-task, stop, say so, and step up a size. Several independent
projects: agree on an order and brainstorm them one at a time.

## Step 4 - The written design

Write a plain document a capable builder could plan from without asking again:

- intent and the why;
- goals, non-goals, anti-goals;
- constraints;
- approaches considered, what each trades off, which one was chosen and why;
- the parts of the how the partner decided;
- what is left to the builder.

**Where it lives:** the Design section at the top of
`docs/<track>-plan.md` (this repo keeps one plan file per volume); no separate
design file unless the partner asks for one.

**Optional builder check:** hand the design to a fresh reviewer (the host's
subagent tool, or `expert-panel-review`) and keep one round of questions. Sort
the questions into answered-already, minor (settle it yourself, mark the call),
and theirs (only the partner can answer). Bring only the "theirs" pile.

## Step 5 - Hard gate

<HARD-GATE>
Nothing gets built until the partner approves the design: no product code, no
scaffolding, no dependency install, no implementation skill. Reading and
exploring are fine.
</HARD-GATE>

Two exceptions: the partner opted out of the questions (the gate goes with the
conversation), or an agreed spike - labelled throwaway; keeping what it
produced is a new request and comes back through this gate.

## Step 6 - Hand-off

After approval, invoke `writing-plans` and no other implementation skill. Slice
the work with `planning-and-task-breakdown` when the plan needs tasks.

## Red flags

| Thought | Reality |
|---|---|
| "I'll offer a menu of what they might want" | Options steer. Ask them to describe it first. |
| "I'll fill in sensible defaults" | Fine - say them out loud; a default they never heard is one they could not reject. |
| "I've answered their questions, so I'll write the doc" | Lay out the approaches first, in their own message. |
| "They said 'sounds good' to the idea" | Approval covers what you showed them; a document you have not written is not approved. |
| "The spike works, I'll keep building" | Keeping it is a new request; back through the gate. |

## Anti-patterns

- Asking what the repository, the spec or the earlier conversation answers.
- Batching several questions when one answer would change the rest.
- Writing code to "show" an approach before the design is approved.
- Producing a long design when a short one settles the open choice.

## Non-goals (trimmed from the donor)

- Long verbatim dialogue scripts and UI mockup rounds: this repo has no UI tier
  (D89-K2); use a text sketch when the artifact is visual.
- A separate `DESIGN.md` file type: the design lives in the plan's Design
  section.
- A mandatory builder subagent round: the check is optional and capped at one.

## Relations

- `think-before-act`: whether to act at all; this skill shapes WHAT to build.
- `writing-plans`: the next step after design approval.
- `planning-and-task-breakdown`: ordered slices once the design is agreed.
- `expert-panel-review`: optional design review (the builder check).
- `adjudication-walkthrough`: when the open question is a ruling, not a design.
