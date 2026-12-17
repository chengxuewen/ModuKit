# Tutorial 09 - Concepts and glossary

Read this before the operator/configuration chapters. The canon deep dives
are in [../modules/00-overview.md](../modules/00-overview.md); this page is
the shared vocabulary used by the rest of the tutorials.

| Term | Meaning | Where it lives |
|---|---|---|
| Bundle | The managed unit: one manifest plus its artifact(s) and resources | `docs/modules/05-manifest-and-deployment.md` |
| Placement (`dl` / `exe`) | How a bundle runs: in-process shared library or supervised child process | `docs/modules/01-bundle-placement-model.md` |
| Service | A named callable registered in the kernel registry | `docs/modules/02-service-model.md` |
| Topic / bus | Named byte channels with QoS; subscribers and publishers meet on the bus | `docs/modules/06-topics-and-bus.md` |
| Manifest (`modukit.toml`) | Deploy-tier TOML: identity, entry, dependencies, config declarations and the `[[files]]` hash checklist | `docs/modules/05-manifest-and-deployment.md` |
| Pack / verify | Pack turns a directory + manifest into a deterministic bundle; verify re-hashes it and checks the artifact is listed | `modukit-bundle pack|verify` |
| Install root | The host tree: `bundles/<id>/<version>/`, `data/<id>/`, `staging/`, `objects/` | `docs/env.md` |
| Active marker | `<install-root>/bundles/<id>/active`: version the next boot starts | `docs/modules/03-lifecycle-state-machine.md` §9 |
| Pending marker | `<install-root>/bundles/<id>/update.pending`: staged next-start candidate | `docs/modules/03-lifecycle-state-machine.md` §9 |
| ConfigAdmin | Declared `config_live` keys, defaults, persisted overrides and the `config/<bundle-id>` event | `docs/modules/05-manifest-and-deployment.md` §6 |
| Timer / clock | Kernel clock domains (`real` / `sim` / `step`) and absolute-deadline timer jobs | `docs/modules/03-lifecycle-state-machine.md` |
| Ops face | Read-only host commands `lb`, `query`, `dm`, `header`; plus `status` / `graph` | `docs/modules/10-observability-and-debugging.md` |
| Record / replay | mcap recording of an explicit topic allowlist and replay into a booted deployment | `docs/modules/09-recording-and-replay.md` |
| Capability | Manifest declaration (vocabulary in `docs/capability-ledger.md`); enforcement policy is trigger-gated | `docs/architecture.md` §7 |

Three laws worth keeping in mind:

1. **Placement is a deployment property** - the same artifact may run as
   `dl` or `exe`; the process wall exposes wire frames, never Rust objects.
2. **The manifest is the trust root** - `[[files]]` covers every member, and
   the installer re-hashes before touching the install root.
3. **Read-only means read-only** - `modukit status`, `modukit graph`,
   `modukit-host --ops=...` never mutate the install tree.
