#!/usr/bin/env bash
# demo-composed (B5, adoption-last-mile): standing gate wrapper over the
# coherent composed example in examples/composed-app/run.sh (C++ native band:
# service + bus + config + timer + ops + record/replay + update).
set -uo pipefail
cd "$(dirname "$0")/.."

out=$(bash examples/composed-app/run.sh 2>&1)
rc=$?
printf '%s\n' "$out"
if [ "$rc" -ne 0 ] || ! printf '%s\n' "$out" | grep -q "COMPOSED-APP PASS"; then
  echo "demo-composed: RED (composed example did not print COMPOSED-APP PASS)"
  exit 1
fi
echo "demo-composed: PASS"
