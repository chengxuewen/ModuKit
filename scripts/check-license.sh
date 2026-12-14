#!/usr/bin/env bash
# check-license.sh -- the license surfaces must agree.
#
# WHAT IT CHECKS
#   1. LICENSE-APACHE exists and is the Apache-2.0 text.
#   2. LICENSE-MIT exists and is the MIT text.
#   3. Cargo.toml declares the workspace SPDX id (D1: "MIT OR Apache-2.0").
#   4. README.md has a License section that states the same SPDX id and links both files.
#   5. NOTICE exists and names that SPDX id.
#
# WHY (C0)
#   The README pointed at a LICENSE file once with no file behind it, and the dual-license
#   decision (D1) is stated in four places that nothing compared. Consistency without a
#   check is a mood.
#
# SELF-TEST FIRST (C0): a scratch tree with a mismatched README SPDX and no LICENSE-MIT is
# observed red; the corrected tree is green. Repo files are never touched.
set -uo pipefail
SELF=$(realpath "$0")
cd "$(dirname "$0")/.." || exit 2

ROOT="${LICENSE_ROOT:-$PWD}"
fail=0

ok()  { printf 'ok %s\n' "$*"; }
bad() { printf 'FAIL %s\n' "$*"; fail=1; }

cargo_spdx() {
  grep -E '^license[[:space:]]*=' "$ROOT/Cargo.toml" 2>/dev/null | head -1 \
    | sed -E 's/^[^"]*"([^"]*)".*$/\1/'
}

check_license_surfaces() {
  local want="$1"
  # 1) Apache text
  if [ ! -f "$ROOT/LICENSE-APACHE" ]; then
    bad "LICENSE-APACHE missing"
  elif ! grep -q 'Apache License' "$ROOT/LICENSE-APACHE" \
    || ! grep -q 'Version 2.0' "$ROOT/LICENSE-APACHE"; then
    bad "LICENSE-APACHE is not the Apache-2.0 text"
  else
    ok "LICENSE-APACHE is Apache-2.0 text"
  fi

  # 2) MIT text
  if [ ! -f "$ROOT/LICENSE-MIT" ]; then
    bad "LICENSE-MIT missing"
  elif ! grep -q 'MIT License' "$ROOT/LICENSE-MIT" \
    || ! grep -q 'Permission is hereby granted' "$ROOT/LICENSE-MIT"; then
    bad "LICENSE-MIT is not the MIT text"
  else
    ok "LICENSE-MIT is MIT text"
  fi

  # 3) Cargo manifest id
  if [ "$want" = "MIT OR Apache-2.0" ]; then
    ok "Cargo.toml license = $want"
  else
    bad "Cargo.toml license is '${want:-<missing>}', expected 'MIT OR Apache-2.0'"
  fi

  # 4) README section: same id, both links
  if ! grep -qE '^##+ License' "$ROOT/README.md" 2>/dev/null; then
    bad "README.md has no License section"
  else
    local section
    section=$(sed -nE '/^##+ License/,/^##+ /p' "$ROOT/README.md")
    if ! printf '%s' "$section" | grep -qF -- "$want"; then
      bad "README.md License section does not state '$want'"
    elif ! printf '%s' "$section" | grep -q 'LICENSE-APACHE' \
      || ! printf '%s' "$section" | grep -q 'LICENSE-MIT'; then
      bad "README.md License section does not link both license files"
    else
      ok "README.md License section states '$want' and links both files"
    fi
  fi

  # 5) NOTICE names the id
  if [ ! -f "$ROOT/NOTICE" ]; then
    bad "NOTICE missing"
  elif ! grep -qF -- "$want" "$ROOT/NOTICE"; then
    bad "NOTICE does not name '$want'"
  else
    ok "NOTICE names '$want'"
  fi
}

if [ "${1:-}" = "--self-test" ]; then
  s=$(mktemp -d)
  trap 'rm -rf "$s"' EXIT
  mkdir -p "$s"
  printf 'Apache License\nVersion 2.0, January 2004\n' > "$s/LICENSE-APACHE"
  printf 'MIT License\n\nPermission is hereby granted\n' > "$s/LICENSE-MIT"
  printf '[workspace.package]\nlicense = "MIT OR Apache-2.0"\n' > "$s/Cargo.toml"
  printf '# x\n\n## License\n\nMIT OR Apache-2.0\nSee [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).\n' > "$s/README.md"
  printf 'This product is licensed under MIT OR Apache-2.0.\n' > "$s/NOTICE"
  if ! LICENSE_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-license.sh): clean tree did not green"
    LICENSE_ROOT="$s" bash "$SELF"
    exit 1
  fi
  # Plant a stale README SPDX id.
  printf '# x\n\n## License\n\nApache-2.0 only\nSee [LICENSE-APACHE](LICENSE-APACHE).\n' > "$s/README.md"
  if LICENSE_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-license.sh): drifted README SPDX NOT caught"
    exit 1
  fi
  # Repair the README, then remove the MIT text.
  printf '# x\n\n## License\n\nMIT OR Apache-2.0\nSee [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).\n' > "$s/README.md"
  rm -f "$s/LICENSE-MIT"
  if LICENSE_ROOT="$s" bash "$SELF" >/dev/null 2>&1; then
    echo "self-test FAIL (check-license.sh): missing LICENSE-MIT NOT caught"
    exit 1
  fi
  echo "self-test OK (check-license.sh): drifted SPDX red, missing MIT red, clean green"
  exit 0
fi

check_license_surfaces "$(cargo_spdx)"

if [ "$fail" -eq 0 ]; then
  printf 'check-license: PASS\n'
fi
exit "$fail"
