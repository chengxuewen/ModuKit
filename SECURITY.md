# Security policy

## Reporting a vulnerability

Do **not** open a public issue for a suspected vulnerability. Report it privately
to the maintainers through the repository owner contact on the hosting platform
(Gitee `chengxuewen/ModuKit`), including:

- the affected surface: the C ABI (`contracts/modukit_embed.h`), the process wire
  (`modukit_wire.h` / `proc_wire`), bundle loading, manifest/bundle parsing, or an
  environment/script layer;
- a minimal reproduction; and
- the impact you believe it has.

You will get an acknowledgement, then a fix or a written decision on scope.

## Scope and expectations

- The framework parses untrusted input through the wire decoder and bundle
  manifests, and loads bundles through `dlopen`/child processes; `unsafe` blocks
  and the FFI boundary are the highest-value targets.
- Panics must never unwind across the C ABI: the boundary catches or aborts
  (`catch_unwind` / `panic = "abort"` at the seam); the napi-side lesson is PIT-30
  (typed error arm - panics never cross the FFI boundary).
- Every `unsafe` block carries a `// SAFETY:` rationale (see
  `.agents/rules/rust/security.md`).
- The `cargo-deny` leg runs `cargo deny check licenses bans advisories` (the same
  command as the `deny` pixi task and the local gate): license policy, banned
  crates and dependency advisories are checked when the pinned tool resolves; a
  missing binary skips loudly with the fix, never silently.
  `deny.toml` carries no `[advisories]` section, so cargo-deny uses its default
  advisory database settings and the advisory leg runs as part of the gate.
- Secrets must never enter the tree. Generated host layers, local MCP credentials
  (`.agents/mcp.local.json`), and local MCP echoes are gitignored.
