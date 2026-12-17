# Tutorial 05 - Embed from your language

One kernel, four ways to drive it. Every band walks the SAME verb chain -
install -> resolve -> start -> state -> service_call -> ... -> stop - and
every host demo below is a standing gate leg, so what you read is what CI
runs. Counts and the full verb list live in
[../capability-ledger.md](../capability-ledger.md) (never in prose).

The kernel behind all four faces is the ambient Rust process-global in
`libmodukit_core` (`crates/modukit-core/src/embed.rs`); the bands differ
only in how they reach it. Chapter 02's manifest applies unchanged - each
demo builds one via its `manifest_for` helper.

## C - the identity story (plain C, no wrapper)

`examples/c/host_demo.c` includes the contract header and calls the verbs
directly - there is no generated layer to trust. The walk is quoted from
`main` in `examples/c/host_demo.c`:

<!-- cite path="examples/c/host_demo.c" symbol="modukit_embed_abi_version" -->
```c
  /* [1] embed_abi_version: the handshake probe. */
  check(modukit_embed_abi_version() == MODUKIT_EMBED_ABI_VERSION,
        "[1] embed_abi_version == 1");

  /* [2] install: manifest-v0 TOML in, kernel-owned canonical id out. */
  char toml[1024];
  manifest_for(so_path, toml, sizeof(toml));
  const char *bundle_id = NULL;
  const int32_t installed = modukit_install(toml, &bundle_id);
  check(installed == 0 && bundle_id != NULL &&
            strcmp(bundle_id, BUNDLE_ID) == 0,
        "[2] install -> canonical id (kernel-owned bytes)");
```

It drives install/resolve/start/state/service_call (the `hello` echo of
the C fixture)/find_services (the S1 filter query)/stop, then uninstalls.

```bash
bash scripts/demo-stage4-m1.sh    # ends: C-DEMO PASS (rides the cpp leg)
```

## C++ - the generated wrapper

`examples/cpp/host_demo.cc` drives the generated `HostEmbedV1` wrapper
(`bindings/cpp`, face B): typed `Status` results, the protoc messages, and
the same scenes the C demo mirrors. Run:

```bash
bash scripts/demo-stage4-m1.sh    # ends: CPP-DEMO PASS
```

The manifest build point is `manifest_for` in `examples/cpp/host_demo.cc`
(quoted in chapter 02); the walk starts in `main` in the same file.

## Python - the generated ctypes floor

`examples/py/host_demo.py` uses `bindings/py/modukit_embed.py` - a
GENERATED ctypes floor (D100: re-emitted from `contracts/modukit_embed.h`
at gate time; DO NOT EDIT, D63). Run:

```bash
bash scripts/demo-wave2-py.sh     # the M1 walk (auto-skips without the cpp fixture)
```

The bind is quoted from `main` in `examples/py/host_demo.py` - the ctypes
floor wraps the loaded kernel in one call:

<!-- cite path="examples/py/host_demo.py" symbol="skin.bind" -->
```python
    try:
        lib = skin.bind(ctypes.CDLL(core_so))
    except OSError as exc:
        print("SKIP: kernel .so not loadable (%s)" % exc)
        return 77
```

The manifest build point is `manifest_for` in `examples/py/host_demo.py`
(including the `DEMO_PY_SABOTAGE` lever). Note the auto-
SKIP copy on the leg: it tells you to run chapter 02's m1 first - the py
walk drives the real built cpp fixture `.so`.

## JS - the generated napi bridge

`examples/js/host_demo.js` uses the napi bridge (`crates/modukit-js`,
D102) through the generated facade `target/js/modukit_embed.js`. Run:

```bash
bash scripts/demo-wave2-js.sh     # the M1 walk (its SKIP copy names the prerequisite)
```

The import chain is quoted from the file header and require block of
`examples/js/host_demo.js` - the facade over the napi bridge, loaded like any
module:

<!-- cite path="examples/js/host_demo.js" symbol="facade (target/js/modukit_embed.js" -->
```js
 * facade (target/js/modukit_embed.js, re-emitted from
 * contracts/modukit_embed.h by scripts/demo-wave2-js.sh) over the generated
 * napi bridge (.node), which dlopens the ambient Rust process-global kernel
```

<!-- cite path="examples/js/host_demo.js" symbol="node:fs" -->
```js
const fs = require('node:fs');
const path = require('node:path');
const { Buffer } = require('node:buffer');
```

The word-list comment in `examples/js/host_demo.js` describes the honest
chain; the leg header documents the pinned-env
`LD_PRELOAD` the fixture chain rides (Linux-only, WSL on Windows).

## Use ModuKit as a dependency (external projects)

Everything above lives inside this repository. A project OUTSIDE it uses the
installed package instead — no source tree, no build variables:

```bash
cmake --install build/presets/default --prefix /opt/modukit
```

```cmake
# the consumer's own CMakeLists.txt
find_package(ModuKit 0.1 REQUIRED COMPONENTS core)   # or core cpp
add_executable(my_host main.c)
target_link_libraries(my_host PRIVATE ModuKit::core)
```

```bash
cmake -S . -B build -G Ninja -DCMAKE_PREFIX_PATH=/opt/modukit
cmake --build build
```

`ModuKit::core` is the static C ABI library (system libraries already carried
in the target); `ModuKit::cpp` adds the header-only `modukit_embed.hpp`
wrapper; `ModuKit::embed` is the cdylib when you prefer to load it by path
(the Python/JS bands do). A pkg-config consumer instead compiles with
`cc main.c $(pkg-config --cflags --libs modukit)` and
`PKG_CONFIG_PATH=/opt/modukit/lib/pkgconfig`.

The working example is `examples/external-consumer/` (C and C++ in one
out-of-tree project), and the full `cmake-smoke` leg runs exactly these
commands: install the package, configure that consumer with only
`CMAKE_PREFIX_PATH`, build it, and walk install → resolve → start → stop →
uninstall against a packed bundle.

## What each band proves

| Band | Floor | Proven by |
|---|---|---|
| C | hand-written calls on `modukit_embed.h` | `examples/c/host_demo.c` (E2) |
| C++ | generated `modukit_cpp` wrapper | `examples/cpp/host_demo.cc` (m1 leg) |
| Python | generated ctypes floor | `examples/py/host_demo.py` (wave2-py leg); out-of-tree `examples/external-py/host.py` |
| JS | generated napi bridge + facade | `examples/js/host_demo.js` (wave2-js leg); out-of-tree `examples/external-js/host.mjs` |

## Language support matrix (B6)

| Band | Native author path | In-repo host demo | Script bundle door | Out-of-tree installed-prefix path | Remaining follow-ups |
|---|---|---|---|---|---|
| Rust | full (`modukit new rs`, cdylib handshake + C host) | `demo-rs-examples` | not a script runner | n/a (native bundle path) | library-wrap example |
| C | full (`modukit new c`, CMake package) | `examples/c/host_demo.c` | n/a | `examples/external-consumer` | — |
| C++ | full (`modukit new cpp`, package + generated wrapper) | `examples/cpp/host_demo.cc` | n/a | `examples/external-consumer` | — |
| Python | n/a | `examples/py/host_demo.py` | full (wire-native exe bundle) | `examples/external-py/host.py` on `<prefix>/bindings/py` | — |
| JS | n/a | `examples/js/host_demo.js` | full (wire-native exe bundle) | `examples/external-js/host.mjs` on `<prefix>/bindings/js` | — |

Installed bindings (B6): `cmake --install` places the generated Python floor
at `<prefix>/bindings/py/modukit_embed.py`, the JS facade at
`<prefix>/bindings/js/modukit_embed.js` and the native napi bridge at
`<prefix>/bindings/js/modukit_js.node` (Linux/WSL validated; Windows/macOS
unverified, Node ABI/platform-specific). The Python floor is ingested by
`PYTHONPATH=<prefix>/bindings/py`; the JS facade needs
`MODUKIT_JS_BRIDGE=<prefix>/bindings/js/modukit_js.node` and
`MODUKIT_CORE_SO=<prefix>/lib/libmodukit_core.so` (the example sets both).
The installed faces are byte-identical copies of the codegen goldens; to
regenerate from the C header use the documented `protoc-gen-modukit
--embed_header` / `regen-golden` step. No PyPI/npm distribution packages are
created in this round.

Generated per-language API reference for the embedding face (built from
`contracts/modukit_embed.h` and the binding goldens): [C](../reference/api/c.md),
[C++](../reference/api/cpp.md), [Python](../reference/api/python.md),
[JS](../reference/api/js.md); index at
[reference/api/README.md](../reference/api/README.md).

Standing out-of-tree proof:

```bash
bash scripts/demo-external-hosts.sh    # EXTERNAL-PY PASS + EXTERNAL-JS PASS
```

## Next

Chapter 06: flip the roles - your Python or JS program BECOMES the bundle,
spawned by the kernel across the exe wall.
