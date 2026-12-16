# ModuKit Model Tiers

> Verified 2026-12-16 against `opencode models`: only two models are available
> through the configured `new-api` provider.

## Available models

| Model | Role | When to use |
|---|---|---|
| `new-api/flash` | Default | Everyday coding, review, search, planning and agent work; project default in `.opencode/opencode.json` |
| `new-api/max` | Heavy task | Explicitly requested deep reasoning, architecture, security audit or hard debugging where the default is not enough |

## Selection guide

1. Use the project default `new-api/flash` unless a task clearly needs heavier
   reasoning or the maintainer asks for it.
2. Switch to `new-api/max` for complex architecture decisions, tricky
   multi-step debugging and security review.
3. Keep the model choice explicit in the session or task; do not add provider
   aliases or fallback chains that the host does not expose.

## Provider note

`new-api` is the only provider allowed by the project `policies` array in
`.opencode/opencode.json` (`provider.use` deny for `*`, allow for `new-api`).
The model names above are the exact IDs returned by `opencode models`; verify
with `opencode models` before adding or changing a model reference.
