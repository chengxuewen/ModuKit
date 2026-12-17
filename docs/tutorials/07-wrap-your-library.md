# Tutorial 07 - Wrap your library

Most teams already own a library worth exposing: a parser, a codec, a
numeric kernel. This chapter turns one into a ModuKit bundle with a thin
adapter - the library itself stays untouched, and the adapter is the only
new code.

The four parts of the chapter are standing gate legs, so every command
below is replayed by the repo:

```bash
bash scripts/demo-wrap-c.sh        # demo-wrap-c: PASS    (C: cJSON)
bash scripts/demo-wrap-cpp.sh      # demo-wrap-cpp: PASS  (C++: cJSON via ModuKit::cpp)
bash scripts/demo-wrap-py.sh       # demo-wrap-py: PASS   (Python: stdlib json)
bash scripts/demo-wrap-js.sh       # demo-wrap-js: PASS   (JS: built-in JSON)
```

Each leg documents its own red lever; run them to see the proof fail on
purpose:

```bash
DEMO_WRAP_C_SABOTAGE=1 bash scripts/demo-wrap-c.sh          # expect RED, exit 1
DEMO_WRAP_CPP_SABOTAGE=1 bash scripts/demo-wrap-cpp.sh      # expect RED, exit 1
DEMO_WRAP_PY_SABOTAGE=1 bash scripts/demo-wrap-py.sh        # expect RED, exit 1
DEMO_WRAP_JS_SABOTAGE=1 bash scripts/demo-wrap-js.sh        # expect RED, exit 1
```

## Part 1 - a C library (cJSON)

The example lives in `examples/wrap-c-library/`:

```text
third_party/cjson/   cJSON 1.7.18 sources + LICENSE, pin + hashes in NOTICE
src/bundle.c         the adapter: ONE service, calls the library
host.c               install -> resolve -> start -> service_call -> stop
CMakeLists.txt       find_package(ModuKit) + pack adapter
```

Only `examples/wrap-c-library/src/bundle.c` is new logic. Its call slot
really executes the library - parse the request, walk the object, answer a
summary (quoted below at the two load-bearing calls in `summarize_call`):

<!-- cite path="examples/wrap-c-library/src/bundle.c" symbol="summarize_call" -->
```c
  cJSON *root = cJSON_Parse(text);
...
  char *encoded = cJSON_PrintUnformatted(reply);
```

The adapter maps size problems to its own negative codes (below -100, D27)
instead of truncating, and registers exactly one service in `start()`.

### Three rules the example follows

1. **Vendor the source, not the build system.** cJSON ships its own
   CMakeLists; the example does not vendor it - the three files that
   matter (`cJSON.c`, `cJSON.h`, `LICENSE`) are copied unmodified and
   compiled by the example's CMakeLists. `NOTICE` carries the upstream
   pin (tag `v1.7.18`), the tarball sha256 and the file hashes.
2. **The id lives once.** `MODUKIT_BUNDLE_ID` is a CMake property; the
   generated `bundle_identity.h` feeds the descriptor, and the pack adapter
   writes `modukit.toml` from the same property. Nothing is typed twice.
3. **The host proves the library's output, not a placeholder.** The
   assertion is the exact JSON cJSON produces (the `WRAP-C-HOST PASS` check
   in `examples/wrap-c-library/host.c`):

```text
ok:   service_call summarize answers the cJSON summary verbatim
library output: {"keys":3,"sum":6}
WRAP-C-HOST PASS (cJSON 1.7.18 summarize -> {"keys":3,"sum":6})
```

### The red lever

The leg's falsifiability point is the packed artifact's bytes: flip one
byte in a copy and both doors must refuse it - `modukit-bundle verify`
reports the checklist mismatch, and `install` refuses the tampered member
before the install root is touched. The green run replays that red inline:

```text
[3] SABOTAGE PASS (tampered byte -> verify red + install red)
```

## Part 2 - a Python module (stdlib only)

`examples/wrap-py-app/` wraps a module a team could already own
(`app.py`, stdlib `json` normalization). `bundle.py` adds only the wire
skin and two service bodies (`on_call` and `rt.serve`); the runtime itself
is the one copy in `bindings/py/bundle_runtime.py`, which `bundle.py`
locates at run time instead of carrying a second copy:

```text
[1] wrap-py green (normalize + key-count through the wire)
[2] SABOTAGE PASS (bogus runner refused at the spawn door, rc=-1)
```

The manifest is an `exe` manifest whose `runner` is an **absolute**
interpreter path - a site fact, so the file ships as `modukit.toml.in` and
the leg renders it with the interpreter it resolved from PATH. The lever
is that runner: a non-existent path must be refused when the kernel spawns
the child, never treated as a soft failure.

## Part 3 - the same library from C++ (`ModuKit::cpp` host)

`examples/wrap-cpp-library/` mirrors Part 1 with a C++ adapter
(`src/bundle.cc`) and a C++ host (`host.cc`) that uses the generated
`ModuKit::cpp` wrapper from the installed package. The adapter reuses the
same cJSON 1.7.18 pin (`NOTICE` carries the hashes), so no new vendor
dependency enters the tutorial.

<!-- cite path="examples/wrap-cpp-library/src/bundle.cc" symbol="wrap_cpp_summarize_call" -->
```cpp
  cJSON *root = cJSON_Parse(text.c_str());
...
  const size_t len = std::strlen(encoded);
```

The host walks the same lifecycle through `modukit::Kernel` and asserts the
library's real output:

<!-- cite path="examples/wrap-cpp-library/host.cc" symbol="main" -->
```cpp
  auto st = kernel.install(manifest.c_str(), &id);
...
  st = kernel.service_call(
```

```text
WRAP-CPP-HOST PASS (cJSON 1.7.18 summarize -> {"keys":3,"sum":6})
```

The red lever is the same packed-artifact byte tamper as Part 1, replayed
inline by the leg:

```text
[3] SABOTAGE PASS (tampered byte -> verify red + install red)
```

## Part 4 - a JavaScript module (built-in JSON)

`examples/wrap-js-app/` wraps a pure-JS module a team could already own
(`app.mjs`, built-in `JSON` normalization). `bundle.mjs` adds only the wire
skin over `bindings/js/bundle_runtime.mjs`, which it locates at run time
instead of copying:

<!-- cite path="examples/wrap-js-app/bundle.mjs" symbol="onCall" -->
```js
function onCall(method, input) {
...
  if (method === 'normalize') {
```

The manifest ships as `modukit.toml.in` with an absolute `@RUNNER@`
rendered by the leg. The proof is the module's real output over the wire,
plus the bogus-runner refusal replayed inline:

```text
[1] wrap-js green (normalize + key-count through the wire)
[2] SABOTAGE PASS (bogus runner refused at the spawn door, raw=-1)
```

## What the four proofs buy you

- The C and C++ halves prove the `dl`/C-ABI path with a real library: your
  code links nothing from ModuKit; it only exports the v1 handshake and calls
  the borrowed host table once. The C++ host uses the generated wrapper.
- The Python and JS halves prove the process-band path for code that is
  already Python or JavaScript: no library to vendor, no build system to
  fight.
- All four are graded: every run rebuilds, repacks, reinstalls and re-runs,
  so a drifted adapter or a rotted pin reddens immediately.

## Next

Chapter 08 composes the two bundles: a consumer that requires the cJSON
provider, and the clean-clone rehearsal checklist.
