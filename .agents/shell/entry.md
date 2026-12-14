# Entry (this workspace)

> The thin entry contract. ModuKit is a standalone repo; `PolyOrch/` is an upstream
> submodule consumed by the CMake graph (C2), never project content.

| Action | Command form |
|---|---|
| Run the local gate (single census) | `bash scripts/check.sh` (or `pixi run ci`) |
| Regenerate host layers | `pixi run agents sync` |
| Verify generated layers | `pixi run agents check` |
| Build or test Rust | `pixi run cargo ...` (pixi is the single toolchain, B4) |
| Run one demo leg | `pixi run demo <leg>` or `bash scripts/demo-<name>.sh` |
| Front door (human convenience) | `./modukit.sh <task> [args...]` |
| Scaffold a bundle | `pixi run modukit new <c\|cpp\|py\|js>` |

Rules:

- `pixi.toml` is the single task-name source; `modukit.sh` is a passthrough with three
  owned exit codes (`-h` -> 0, no args -> 2, pixi missing -> 127). `scripts/check-entry.sh`
  holds both halves of that contract: the codes, and the promise that every task named in
  the USAGE block exists in `pixi.toml`.
- The generator is the single source of host layers; never hand-edit a generated layer.
- A SKIP is printed and counted; it is never silently green.
