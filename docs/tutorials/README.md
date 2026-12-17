# ModuKit Tutorials

Hands-on learning paths. Commands marked as gate legs run under
`bash scripts/check.sh` on a local checkout; the GitHub workflow is a standby
mirror of that same script. Code blocks quoted from repository source carry a
`path` + `symbol` anchor and a verifiable snippet (checked by
`scripts/check-tutorial-citations.py`); exact line numbers are intentionally
not used because they drift.

## Who this is for

| You are | Start at | Then |
|---|---|---|
| A newcomer ("what is this thing?") | chapter 01 | chapter 09 glossary, then the [feature gallery](../features.md) |
| A bundle author (C / C++ / Rust / Python / JS) | chapter 02 | chapters 03-04, then 06 for script bundles or 16 for Rust |
| An embedder (your app drives the kernel) | chapter 05 | chapters 03-04 for the model behind the verbs; [API reference](../reference/api/README.md) |
| An operator (configure, deploy, observe, update) | chapter 10 | chapters 11-15 |

## Platform note

Validated: Linux native, or WSL on Windows (the bash demo legs are
Linux-shaped; the CMake/package face has Windows naming rules, but the
native kernel is not compilable on Windows until a PAL project lands - see
[../env.md](../env.md)). macOS is not a pixi platform today - `pixi.toml`
declares linux-64/win-64 only.

## The band-choice table

| Band | Bundle face | Host/embed face | Placement |
|---|---|---|---|
| C | `test-bundles/c/c-example` (pure C, one file) | `examples/c/host_demo.c` | dl |
| C++ | `test-bundles/cpp/cpp-example` (generated shelf) | `examples/cpp/host_demo.cc` | dl |
| Rust | `modukit new rs` (self-contained cdylib handshake) | `examples/rs/` demos | dl |
| Python | `test-bundles/py/py_echo.py` (script, exe wall) | `examples/py/host_demo.py` (ctypes) | exe |
| JS | `test-bundles/js/js_echo.mjs` (script, exe wall) | `examples/js/host_demo.js` (napi) | exe |

## Chapters

The chapters keep their numbers and are grouped by visiting path (the same
groups appear in `book/toc.toml`).

### Start here

1. [First run](01-first-run.md) - 60 seconds, full lifecycle.
2. [Your first bundle](02-first-bundle.md) - manifest, install gates, the
   sabotage levers (C and C++ bands). Sample manifest:
   [fixtures/manifest-sample.toml](fixtures/manifest-sample.toml).
2b. [The C++ tutorial series](02b-cpp-tutorial-series.md) - eight minimal
   steps (hello / echo / bus / driver / two consumers / compose), CppMS-style
   progressive projects.
3. [The bus](03-the-bus.md) - topics, late-join, the clock bell.
4. [The exe wall](04-the-exe-wall.md) - processes, crash/revive,
   ORPHAN-PROOF.

### Authoring and embedding

5. [Embed from your language](05-embed-from-your-language.md) - C, C++, Rust,
   Python, JS hosts and the generated [API reference](../reference/api/README.md).
6. [Script bundles](06-script-bundles.md) - the Python/JS bundle door and
   the hidden contracts, including the runner policy.
7. [Wrap your library](07-wrap-your-library.md) - an existing C library
   (cJSON) from C and C++, plus stdlib Python and built-in JSON JavaScript
   modules as bundles, with pinned notices.
8. [Compose and rehearse](08-compose-and-rehearse.md) - the two-bundle
   dependency order and the clean-clone rehearsal checklist.

### Concepts and operations

9. [Concepts and glossary](09-concepts-and-glossary.md) - shared terms and
   the three laws.
10. [Configuration and deployment](10-config-and-deploy.md) - install root,
    markers, ConfigAdmin offline path.
11. [Ops, logs, status and graph](11-ops-logs-status-graph.md) - read-only
    JSON/dot/mermaid outputs, dl-only/exe-only visibility and the host log sink.
12. [Recording and replay](12-record-replay.md) - allowlist recording and
    replay into a booted deployment.
13. [Multi-bundle deploy, update and rollback](13-deploy-update-compose.md) -
    update activation, promotion, refusal and rollback pointer switch.
14. [Troubleshooting and error codes](14-troubleshooting.md) - exit codes,
    typed failures and first probes.

### Examples and reference

15. [The composed example](15-composed-example.md) - the C++ native
    end-to-end scenario and the smaller script-band examples.
16. [Rust author path](16-rust-author-path.md) - `modukit new rs`, its C host
    example, pack/install/boot and the sabotage proof.

## Where to go next

- The deep-dive canon: [../modules/00-overview.md](../modules/00-overview.md)
  (reading order for newcomer / bundle author / comm-stack).
- The environment: [../env.md](../env.md).
- The generated per-language lookup: [../reference/api/README.md](../reference/api/README.md).
- Everything the kernel can do: the [feature gallery](../features.md) and
  [../capability-ledger.md](../capability-ledger.md).
