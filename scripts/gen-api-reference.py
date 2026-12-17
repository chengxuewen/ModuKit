#!/usr/bin/env python3
"""Generate and check the per-language embedding API reference (B2).

Inputs (the single source and its generated binding metadata):
  - contracts/modukit_embed.h (the contract ORIGINAL, comment blocks + enums)
  - crates/modukit-codegen/testdata/golden/modukit_embed.hpp (C++ methods)
  - crates/modukit-codegen/testdata/golden/modukit_embed.py (ctypes prototypes)
  - crates/modukit-codegen/testdata/golden/modukit_embed_bridge.rs (JS napi shapes)

Outputs under docs/reference/api/: README.md, c.md, cpp.md, python.md, js.md.

Modes:
  (default)     regenerate the pages under docs/reference/api/
  --check       compare regenerated text byte-for-byte with the checked-in pages
  --self-test   plant a stale page in a scratch dir (RED), regenerate (GREEN)
"""

from __future__ import print_function

import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADER = "contracts/modukit_embed.h"
CPP_GOLDEN = "crates/modukit-codegen/testdata/golden/modukit_embed.hpp"
PY_GOLDEN = "crates/modukit-codegen/testdata/golden/modukit_embed.py"
JS_BRIDGE_GOLDEN = "crates/modukit-codegen/testdata/golden/modukit_embed_bridge.rs"
OUT_DIR = "docs/reference/api"
PAGES = ["README.md", "c.md", "cpp.md", "python.md", "js.md"]

DECL_RE = re.compile(r"int32_t\s+(modukit_[A-Za-z0-9_]+)\s*\(([^;]*?)\)\s*;", re.S)
COMMENT_RE = re.compile(r"/\*.*?\*/", re.S)
ENUM_RE = re.compile(r"typedef\s+enum\s+(\w+)\s*\{(.*?)\}\s*(\w+)\s*;", re.S)
CPP_RE = re.compile(
    r"\[\[nodiscard\]\]\s+Status\s+(\w+)\(([^)]*)\)\s+const\s*\{"
)
PY_PROTO_RE = re.compile(r'^\s*"(modukit_[A-Za-z0-9_]+)":\s*\((.+)\),\s*$')
NAPI_RE = re.compile(
    r'#\[napi\(js_name = "(modukit_[A-Za-z0-9_]+)"\)\]\s*\n'
    r"pub fn \w+\(([^)]*)\) -> ([^{]+)\{",
    re.S,
)


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as handle:
        return handle.read()


def clean_comment(text):
    body = text[2:-2]
    parts = []
    for line in body.splitlines():
        cleaned = line.strip()
        if cleaned.startswith("*"):
            cleaned = cleaned[1:].strip()
        if cleaned:
            parts.append(cleaned)
    return re.sub(r"\s+", " ", " ".join(parts)).strip()


def mask_comments(text):
    def blank(match):
        chunk = match.group(0)
        return "".join("\n" if ch == "\n" else " " for ch in chunk)

    return COMMENT_RE.sub(blank, text)


def split_params(text):
    text = text.strip()
    if not text or text == "void":
        return []
    params = []
    depth = 0
    current = []
    for ch in text:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            params.append("".join(current).strip())
            current = []
        else:
            current.append(ch)
    if current:
        params.append("".join(current).strip())
    return [p for p in params if p]


def parse_param(decl):
    match = re.match(r"^(.+?)\s*([A-Za-z_][A-Za-z0-9_]*)$", decl.strip())
    if not match:
        return {"type": decl.strip(), "name": "", "direction": "in"}
    type_text = re.sub(r"\s+", " ", match.group(1).strip())
    name = match.group(2)
    if name.endswith("_cap"):
        direction = "in (cap)"
    elif name.startswith("out_") or "**" in type_text:
        direction = "out"
    elif "*" in type_text and "const" not in type_text:
        direction = "out"
    else:
        direction = "in"
    return {"type": type_text, "name": name, "direction": direction}


def rung_of(name):
    if name == "modukit_embed_abi_version":
        return "bookkeeping (both rungs)"
    if name.startswith("modukit_sup_"):
        return "exe (supervisor rung)"
    return "in-process (dl rung)"


def load_contract(root):
    header = read(root, HEADER)
    masked = mask_comments(header)
    comments = [
        (m.start(), m.end(), clean_comment(m.group(0)))
        for m in COMMENT_RE.finditer(header)
    ]
    verbs = []
    for match in DECL_RE.finditer(masked):
        name = match.group(1)
        raw_params = match.group(2)
        params = []
        for raw in split_params(raw_params):
            param = parse_param(raw)
            params.append(param)
        desc = ""
        for start, end, text in comments:
            if end <= match.start() and not masked[end : match.start()].strip():
                desc = text
        signature_params = []
        for raw in split_params(raw_params):
            signature_params.append(re.sub(r"\s+", " ", raw.strip()))
        signature = "int32_t %s(%s);" % (
            name,
            ", ".join(signature_params) if signature_params else "void",
        )
        verbs.append(
            {
                "name": name,
                "params": params,
                "description": desc,
                "c_signature": signature,
                "rung": rung_of(name),
            }
        )
    enums = []
    for match in ENUM_RE.finditer(masked):
        tag = match.group(1)
        block = match.group(2)
        values = [
            (m.group(1), m.group(2))
            for m in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(-?\d+)", block)
        ]
        enums.append({"tag": tag, "values": values})
    if not verbs or not enums:
        raise RuntimeError("embed header parse found no verbs/enums")
    return {"verbs": verbs, "enums": enums}


def load_cpp_methods(root):
    text = read(root, CPP_GOLDEN)
    methods = {}
    for match in CPP_RE.finditer(text):
        methods[match.group(1)] = re.sub(r"\s+", " ", match.group(2).strip())
    return methods


def load_py_prototypes(root):
    text = read(root, PY_GOLDEN)
    protos = {}
    for line in text.splitlines():
        match = PY_PROTO_RE.match(line)
        if match:
            body = match.group(2)
            if ", [" in body:
                restype, argtypes = body.split(", [", 1)
                argtypes = "[" + argtypes
            else:
                restype, argtypes = body.split(",", 1)
            protos[match.group(1)] = (restype.strip(), argtypes.strip())
    return protos


def load_js_bridge(root):
    text = read(root, JS_BRIDGE_GOLDEN)
    funcs = {}
    matches = list(NAPI_RE.finditer(text))
    for index, match in enumerate(matches):
        name = match.group(1)
        args_text = match.group(2)
        ret = match.group(3).strip()
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        body = text[match.end() : end]
        keys = re.findall(r'o\.set\("([^"]+)"', body)
        args = []
        for raw in split_params(args_text):
            if raw.startswith("env:"):
                continue
            parts = raw.split(":", 1)
            if len(parts) != 2:
                continue
            arg_name = parts[0].strip()
            arg_type = parts[1].strip()
            type_map = {
                "String": "string",
                "Buffer": "Buffer",
                "i64": "number",
                "i32": "number",
                "f64": "number",
            }
            args.append(
                {
                    "name": arg_name,
                    "type": type_map.get(arg_type, arg_type),
                }
            )
        funcs[name] = {"args": args, "result": ret, "keys": keys}
    return funcs


def enum_class_name(tag):
    stem = tag[len("modukit_") :] if tag.startswith("modukit_") else tag
    return "".join(part.capitalize() for part in stem.split("_"))


def value_name(name):
    return name[len("MODUKIT_") :] if name.startswith("MODUKIT_") else name


def js_field_type(key):
    if key in ("response", "out_buf", "out_value"):
        return "Buffer"
    if key == "out_plugin_id":
        return "string"
    return "number"


def js_return_text(entry):
    result = entry["result"].strip()
    if result == "Result<i32>":
        return "number (raw i32)"
    keys = entry["keys"]
    if keys:
        fields = []
        for key in keys:
            if key == "raw":
                fields.append("raw: number")
            else:
                fields.append("%s: %s" % (key, js_field_type(key)))
        return "{ " + ", ".join(fields) + " }"
    return result


def banner(title, lang_note, regen):
    return (
        "<!-- Generated by scripts/gen-api-reference.py. DO NOT EDIT - edit the "
        "contract or generator instead. -->\n"
        "# %s\n\n"
        "> Generated from `%s` plus the generated binding metadata "
        "(`%s`, `%s`, `%s`).\n"
        "> Regenerate with `%s`; the `api-reference` gate fails on drift.\n"
        "> %s\n"
        "> This page covers the application-to-kernel embedding face; the "
        "bundle-side contracts live in `contracts/modukit_bundle.h`.\n\n"
        % (title, HEADER, CPP_GOLDEN, PY_GOLDEN, JS_BRIDGE_GOLDEN, regen, lang_note)
    )


def param_table(verb):
    if not verb["params"]:
        return "_No parameters._\n"
    lines = [
        "| Parameter | Type | Direction |",
        "|---|---|---|",
    ]
    for param in verb["params"]:
        lines.append(
            "| `%s` | `%s` | %s |"
            % (param["name"], param["type"], param["direction"])
        )
    return "\n".join(lines) + "\n"


def return_rule():
    return (
        "Return channel: a raw `i32` where `>= 0` is success (`0`, or the byte "
        "count written for byte-returning verbs) and a negative value is a "
        "`KernelCode` error (`-code`). Author bundle codes are below `-100` "
        "(D27).\n"
    )


def enum_section_c(enums):
    out = ["## Enums and error codes\n"]
    for enum in enums:
        out.append("### `%s`\n" % enum["tag"])
        out.append("| Name | Value |")
        out.append("|---|---|")
        for name, value in enum["values"]:
            out.append("| `%s` | `%s` |" % (name, value))
        out.append("")
    return "\n".join(out)


def enum_section_wrapper(enums, lang):
    out = ["## Enums and error codes\n"]
    out.append(
        "The wrappers mirror the C enums with the `MODUKIT_` name prefix "
        "dropped; values are verbatim.\n"
    )
    for enum in enums:
        cls = enum_class_name(enum["tag"])
        out.append("### `%s`\n" % cls)
        out.append("| Name | Value |")
        out.append("|---|---|")
        for name, value in enum["values"]:
            out.append("| `%s` | `%s` |" % (value_name(name), value))
        out.append("")
    return "\n".join(out)


def rung_summary(verbs):
    groups = [
        ("Bookkeeping", "bookkeeping (both rungs)"),
        ("In-process rung (`dl`)", "in-process (dl rung)"),
        ("Exe rung (`Supervisor`)", "exe (supervisor rung)"),
    ]
    out = ["## Verbs by rung\n"]
    for label, key in groups:
        names = ["`%s`" % v["name"] for v in verbs if v["rung"] == key]
        if names:
            out.append("- **%s**: %s" % (label, ", ".join(names)))
    out.append("")
    out.append(
        "A `dl` manifest is served by the in-process rung; an `exe` manifest "
        "is served by the separate supervisor rung. The two rungs have "
        "separate ambient kernels and registries (each install door refuses "
        "the other placement).\n"
    )
    return "\n".join(out)


def render_c(verbs, enums):
    out = [
        banner(
            "C embedding API reference",
            "C: include `modukit_embed.h` and call the exported functions directly.",
            "python3 scripts/gen-api-reference.py",
        ),
        return_rule() + "\n",
        rung_summary(verbs) + "\n",
        enum_section_c(enums) + "\n",
        "## Verbs\n",
    ]
    for verb in verbs:
        out.append("### `%s`\n" % verb["name"])
        out.append("Rung: %s\n" % verb["rung"])
        if verb["description"]:
            out.append(verb["description"] + "\n")
        out.append("```c\n%s\n```\n" % verb["c_signature"])
        out.append(param_table(verb))
    return "\n".join(out).rstrip() + "\n"


def render_cpp(verbs, enums, methods):
    out = [
        banner(
            "C++ embedding API reference",
            "C++: include `modukit_embed.hpp` and call methods on the ambient "
            "`modukit::Kernel`; every method returns `modukit::Status` "
            "(`ok()`, `raw()`, `code()`).",
            "python3 scripts/gen-api-reference.py",
        ),
        return_rule() + "\n",
        rung_summary(verbs) + "\n",
        enum_section_wrapper(enums, "cpp") + "\n",
        "## Verbs\n",
    ]
    for verb in verbs:
        method = verb["name"][len("modukit_") :]
        params = methods.get(method)
        if params is None:
            raise RuntimeError("C++ golden missing method: %s" % method)
        signature = "modukit::Status %s(%s) const;" % (method, params)
        out.append("### `%s`\n" % verb["name"])
        out.append("Rung: %s\n" % verb["rung"])
        if verb["description"]:
            out.append(verb["description"] + "\n")
        out.append("```cpp\n%s\n```\n" % signature)
        out.append(param_table(verb))
    return "\n".join(out).rstrip() + "\n"


def render_python(verbs, enums, protos):
    out = [
        banner(
            "Python embedding API reference",
            "Python: `import modukit_embed`; call `modukit_embed.bind(lib)` on a "
            "ctypes-opened kernel library, then call `lib.<verb>(...)`.",
            "python3 scripts/gen-api-reference.py",
        ),
        return_rule() + "\n",
        rung_summary(verbs) + "\n",
        enum_section_wrapper(enums, "python") + "\n",
        "## Verbs\n",
    ]
    for verb in verbs:
        proto = protos.get(verb["name"])
        if proto is None:
            raise RuntimeError("Python golden missing prototype: %s" % verb["name"])
        restype, argtypes = proto
        param_names = [p["name"] for p in verb["params"] if p["name"]]
        call = "lib.%s(%s)" % (verb["name"], ", ".join(param_names))
        out.append("### `%s`\n" % verb["name"])
        out.append("Rung: %s\n" % verb["rung"])
        if verb["description"]:
            out.append(verb["description"] + "\n")
        out.append(
            "```python\n%s\n# ctypes: restype=%s  argtypes=%s\n```\n"
            % (call, restype, argtypes)
        )
        out.append(param_table(verb))
    return "\n".join(out).rstrip() + "\n"


def render_js(verbs, enums, bridge):
    out = [
        banner(
            "JS embedding API reference",
            "JS: load the generated facade (`modukit_embed.js`, `MODUKIT_JS_BRIDGE` "
            "points at the native bridge); every verb is exported 1:1. Out-params "
            "are returned as fields on an object alongside `raw`.",
            "python3 scripts/gen-api-reference.py",
        ),
        return_rule() + "\n",
        rung_summary(verbs) + "\n",
        enum_section_wrapper(enums, "js") + "\n",
        "## Verbs\n",
    ]
    for verb in verbs:
        entry = bridge.get(verb["name"])
        if entry is None:
            raise RuntimeError("JS bridge golden missing verb: %s" % verb["name"])
        args_text = ", ".join(
            "%s: %s" % (arg["name"], arg["type"]) for arg in entry["args"]
        )
        signature = "%s(%s)" % (verb["name"], args_text)
        out.append("### `%s`\n" % verb["name"])
        out.append("Rung: %s\n" % verb["rung"])
        if verb["description"]:
            out.append(verb["description"] + "\n")
        out.append(
            "```js\n%s\n// returns: %s\n```\n"
            % (signature, js_return_text(entry))
        )
        if entry["args"]:
            out.append("| Argument | JS type | Direction |")
            out.append("|---|---|---|")
            for arg in entry["args"]:
                direction = "in (cap)" if arg["name"].endswith("_cap") else "in"
                out.append("| `%s` | `%s` | %s |" % (arg["name"], arg["type"], direction))
            out.append("")
        else:
            out.append("_No arguments._\n")
        extra = [key for key in entry["keys"] if key != "raw"]
        if extra:
            out.append(
                "Returned object fields: `raw` plus %s.\n"
                % ", ".join("`%s`" % key for key in extra)
            )
    return "\n".join(out).rstrip() + "\n"


def render_readme(verbs):
    return (
        "<!-- Generated by scripts/gen-api-reference.py. DO NOT EDIT. -->\n"
        "# Embedding API reference\n\n"
        "Generated per-language lookup for the %d embedding verbs and enum/error "
        "tables in `%s`. The two rungs (`dl` in-process and `modukit_sup_*` exe "
        "supervisor) are listed separately on each page.\n\n"
        "- [C](c.md) - raw `modukit_embed.h` calls.\n"
        "- [C++](cpp.md) - `modukit::Kernel` wrapper methods (`ModuKit::cpp`).\n"
        "- [Python](python.md) - generated ctypes floor (`modukit_embed.py`).\n"
        "- [JS](js.md) - generated facade over the napi bridge (`modukit_embed.js`).\n\n"
        "The Rust kernel reference is rustdoc, generated by `pixi run docs-gen` "
        "(`cargo doc --workspace --no-deps`, indexed at `target/doc`).\n\n"
        "Regenerate with `python3 scripts/gen-api-reference.py`; "
        "`bash scripts/check-api-reference.sh` is the regen-diff gate.\n"
        % (len(verbs), HEADER)
    )


def generate_all(root):
    contract = load_contract(root)
    verbs = contract["verbs"]
    enums = contract["enums"]
    methods = load_cpp_methods(root)
    protos = load_py_prototypes(root)
    bridge = load_js_bridge(root)
    header_names = [v["name"] for v in verbs]
    for label, names in (
        ("C++ golden", set("modukit_" + m for m in methods)),
        ("Python golden", set(protos)),
        ("JS bridge golden", set(bridge)),
    ):
        missing = [name for name in header_names if name not in names]
        if missing:
            raise RuntimeError("%s missing verbs: %s" % (label, ", ".join(missing)))
    return {
        "README.md": render_readme(verbs),
        "c.md": render_c(verbs, enums),
        "cpp.md": render_cpp(verbs, enums, methods),
        "python.md": render_python(verbs, enums, protos),
        "js.md": render_js(verbs, enums, bridge),
    }


def write_pages(root, pages):
    out_dir = os.path.join(root, OUT_DIR)
    if not os.path.isdir(out_dir):
        os.makedirs(out_dir)
    for name, text in pages.items():
        with open(os.path.join(out_dir, name), "w", encoding="utf-8") as handle:
            handle.write(text)


def check_pages(root, pages):
    failures = []
    for name in PAGES:
        path = os.path.join(root, OUT_DIR, name)
        if not os.path.isfile(path):
            failures.append("missing %s/%s" % (OUT_DIR, name))
            continue
        with open(path, encoding="utf-8") as handle:
            on_disk = handle.read()
        if on_disk != pages[name]:
            failures.append("stale %s/%s (rerun python3 scripts/gen-api-reference.py)" % (OUT_DIR, name))
    return failures


def self_test():
    root = ROOT
    pages = generate_all(root)
    scratch = tempfile.mkdtemp(prefix="api-reference-selftest.")
    try:
        os.makedirs(os.path.join(scratch, OUT_DIR))
        for name, text in pages.items():
            with open(os.path.join(scratch, OUT_DIR, name), "w", encoding="utf-8") as handle:
                handle.write(text)
        if check_pages(scratch, pages):
            print("gen-api-reference self-test FAIL: clean pages did not pass")
            return 1
        stale = os.path.join(scratch, OUT_DIR, "c.md")
        with open(stale, "a", encoding="utf-8") as handle:
            handle.write("\nstale planted line\n")
        if not check_pages(scratch, pages):
            print("gen-api-reference self-test FAIL: planted stale page not caught")
            return 1
        write_pages(scratch, pages)
        if check_pages(scratch, pages):
            print("gen-api-reference self-test FAIL: regenerated pages did not pass")
            return 1
        print("gen-api-reference self-test OK (clean green; stale red; regenerated green)")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
    if "--self-test" in argv:
        return self_test()
    pages = generate_all(ROOT)
    if "--check" in argv:
        failures = check_pages(ROOT, pages)
        if failures:
            for failure in failures:
                print("gen-api-reference: RED %s" % failure)
            return 1
        print("gen-api-reference: ok (%d page(s) match the contract and goldens)" % len(PAGES))
        return 0
    write_pages(ROOT, pages)
    print("gen-api-reference: wrote %d page(s) under %s" % (len(PAGES), OUT_DIR))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
