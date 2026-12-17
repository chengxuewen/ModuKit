#!/usr/bin/env bash
# check-api-reference (B2, adoption-followups): regen-diff gate for the
# generated per-language embedding API reference. Fails when any page under
# docs/reference/api/ differs from scripts/gen-api-reference.py output.
set -uo pipefail
cd "$(dirname "$0")/.."
python3 scripts/gen-api-reference.py --check
