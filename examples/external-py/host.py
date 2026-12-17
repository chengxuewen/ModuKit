#!/usr/bin/env python3
"""Out-of-tree Python host example (B6).

Uses ONLY an installed ModuKit package prefix:
  <prefix>/bindings/py/modukit_embed.py   generated ctypes floor
  <prefix>/lib/libmodukit_core.so         kernel cdylib (platform name varies)

Walks install -> resolve -> start -> state ACTIVE -> service_call -> stop ->
in-memory uninstall against a dl bundle manifest. Run from anywhere outside
the repository:

  python3 host.py --prefix <prefix> --manifest <bundle>/modukit.toml \\
      --service com.example.demo [--method hello] [--payload hello]

Prints `EXTERNAL-PY PASS` on success, exits non-zero otherwise.
"""

import argparse
import ctypes
import pathlib
import sys


def core_library(prefix: pathlib.Path) -> pathlib.Path:
    lib_dir = prefix / "lib"
    for name in ("libmodukit_core.so", "modukit_core.dll", "libmodukit_core.dylib"):
        candidate = lib_dir / name
        if candidate.is_file():
            return candidate
    raise SystemExit(f"no kernel library under {lib_dir}")


def absolutize_artifact(manifest_path: pathlib.Path, text: str) -> str:
    base = manifest_path.parent
    out = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith('artifact = "'):
            value = stripped.split('"', 2)[1]
            if not pathlib.Path(value).is_absolute():
                line = f'artifact = "{base / value}"'
        out.append(line)
    return "\n".join(out) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--prefix", required=True)
    parser.add_argument("--manifest", required=True)
    parser.add_argument("--service", required=True)
    parser.add_argument("--method", default="hello")
    parser.add_argument("--payload", default="hello")
    args = parser.parse_args()

    prefix = pathlib.Path(args.prefix).resolve()
    bindings = prefix / "bindings" / "py"
    if not (bindings / "modukit_embed.py").is_file():
        raise SystemExit(f"missing generated Python floor under {bindings}")
    sys.path.insert(0, str(bindings))
    import modukit_embed as skin  # noqa: E402

    lib = skin.bind(ctypes.CDLL(str(core_library(prefix))))
    if lib.modukit_embed_abi_version() != 1:
        raise SystemExit("embed ABI handshake mismatch")

    manifest_path = pathlib.Path(args.manifest).resolve()
    toml = absolutize_artifact(manifest_path, manifest_path.read_text())
    bundle_id = ctypes.c_char_p()
    if lib.modukit_install(toml.encode(), ctypes.byref(bundle_id)) != 0 or not bundle_id.value:
        raise SystemExit("install failed")
    pid = bundle_id.value

    if lib.modukit_resolve(pid) != 0:
        raise SystemExit("resolve failed")
    if lib.modukit_start(pid) != 0:
        raise SystemExit("start failed")
    state = ctypes.c_int32(-1)
    if lib.modukit_state(pid, ctypes.byref(state)) != 0 or state.value != skin.BundleState.STATE_ACTIVE:
        raise SystemExit(f"state is not ACTIVE: {state.value}")

    payload = args.payload.encode()
    response = ctypes.create_string_buffer(len(payload) + 256)
    rc = lib.modukit_service_call(
        args.service.encode(), args.method.encode(), payload, len(payload),
        response, len(response),
    )
    if rc < 0 or response.raw[:rc] != payload:
        raise SystemExit(f"service_call failed rc={rc}")

    if lib.modukit_stop(pid) != 0:
        raise SystemExit("stop failed")
    if lib.modukit_uninstall(pid) != 0:
        raise SystemExit("uninstall failed")
    print("EXTERNAL-PY PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
