# Development Constraints

> Always-on bottom-line layer, mounted in `instructions[]`. Docker/network
> constraints are on demand: [docker.md](docker.md).

## Always-On Core (five bottom-line constraints)

| # | Constraint | Why always-on |
|---|---|---|
| 1 | Verify immediately after every change; on failure STOP, re-read, restore - never stack a fix on an unverified failure. | The largest measured token-waste source in long sessions. |
| 2 | Never weaken or bypass a gate to make a change pass. | Gates are the constitution; weakening one hides the failure it was built to catch. |
| 3 | Never hand-edit a generated layer; edit the true source, then re-sync. | Hand edits are silently overwritten and corrupt the projection contract. |
| 4 | No batch starts without the user's explicit authorization; silence or "continue" is not approval. | Stage gates prevent scope creep and cross-stage mixing. |
| 5 | Every conclusion carries evidence (file:line or a reproducible command); unproven claims are labelled speculation. | The evidence standard every review and audit depends on. |


## Git Commit Rules

### Cargo.lock Must Be Committed
**ALWAYS** commit `Cargo.lock` along with dependency changes. This file tracks exact dependency versions and must be in sync with `Cargo.toml`.

Common mistake: Forgetting to `git add Cargo.lock` after `Cargo.toml` changes. This causes build failures for other developers.

**Checklist before committing:**
- [ ] `Cargo.toml` changes committed
- [ ] `Cargo.lock` changes committed (if dependencies changed)
- [ ] `git status` shows clean working tree
