#!/usr/bin/env python3
"""H12 narrow documentation fact gate.

Machine-checkable facts only: the `deny` task command in pixi.toml vs the
docs/env.md deny row, and the SECURITY.md cargo-deny/advisory statement against
the live deny.toml shape. Semantic README positioning stays manual review.
"""

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent


def fail(message: str) -> None:
    print(f"FAIL doc-facts: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> None:
    pixi = (ROOT / "pixi.toml").read_text(encoding="utf-8")
    match = re.search(r'(?m)^deny\s*=\s*"([^"]+)"', pixi)
    if not match:
        fail("pixi.toml has no deny task value")
    command = match.group(1)

    env_lines = (ROOT / "docs/env.md").read_text(encoding="utf-8").splitlines()
    deny_rows = [line for line in env_lines if re.match(r"^\|\s*`deny`\s*\|", line)]
    if len(deny_rows) != 1:
        fail(f"docs/env.md must carry exactly one `deny` row, found {len(deny_rows)}")
    if f"`{command}`" not in deny_rows[0]:
        fail(
            f"docs/env.md deny row lacks pixi.toml deny command `{command}`: {deny_rows[0]}"
        )

    security = (ROOT / "SECURITY.md").read_text(encoding="utf-8")
    if f"`{command}`" not in security:
        fail(f"SECURITY.md lacks the current cargo-deny command `{command}`")
    stale = [
        "`cargo deny check licenses bans`",
        "this box has no outbound network",
        "`cargo deny check advisories` and `cargo audit` cannot run here",
        "Dependency advisories are outside that command",
        "an offline skip is recorded loudly",
    ]
    for fragment in stale:
        if fragment in security:
            fail(f"SECURITY.md still carries stale fragment: {fragment!r}")

    deny = (ROOT / "deny.toml").read_text(encoding="utf-8")
    has_advisories = bool(re.search(r"(?m)^\s*\[advisories\]", deny))
    if has_advisories:
        expected = "`deny.toml` carries an `[advisories]` section"
    else:
        expected = "`deny.toml` carries no `[advisories]` section"
    if expected not in security:
        fail(f"SECURITY.md advisory fact disagrees with deny.toml: expected {expected!r}")

    print(f"DOC-FACTS ✓ deny command `{command}` aligned across pixi.toml, docs/env.md, SECURITY.md; deny.toml advisory fact matched")


if __name__ == "__main__":
    main()
