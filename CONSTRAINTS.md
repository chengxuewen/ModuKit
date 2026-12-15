# CONSTRAINTS — what "done" means here

Single source of truth for the local quality gate. Two parts:

1. **Anti-gaming rules** (hand-written) — behaviours that are never allowed to make a gate green.
2. **The gate list** — GENERATED from `bash scripts/check.sh --list`. Edit `check.sh`, not the marker region.

## Anti-gaming rules (hand-written)

- Never commit with `--no-verify` — it bypasses the pre-commit hook (agent sync + gate).
- Never add `#[allow(...)]` to silence a warning without a justification comment naming the invariant.
- Never use `#[ignore]` to skip a failing test; the only sanctioned ones are env-gated tests run explicitly.
- Never delete or weaken an assertion to make a red gate green.
- Never hand-edit a generated layer: the `AGENTS.md` marker regions, `CONSTRAINTS.md` region, `.mcp.json`, the `.opencode/opencode.json` `mcp{}`, or the `SKILL.md` registry.
- Any dependency change passes `cargo deny` when the tool resolves; an offline skip is recorded loudly, never silent.
- Fix the cause, not the gate. If a gate is red, the gate is right until proven otherwise.

<!-- BEGIN:ci-gates -->

## Gate list (generated from `bash scripts/check.sh --list`; edit check.sh, not this block)

`pixi run ci` is an alias for `bash scripts/check.sh`; it runs:

1. `fmt`
2. `clippy`
3. `test`
4. `msrv`
5. `gate-i18n`
6. `gate-i18n-selftest`
7. `selftests`
8. `skill-lint`
9. `abs-paths`
10. `book-check`
11. `regen-fdset`
12. `demo-stage1`
13. `demo-stage2`
14. `demo-stage4-m1`
15. `demo-stage4-m2`
16. `demo-stage5-n2`
17. `demo-rs-examples`
18. `demo-wave2-reader`
19. `demo-wave2-clock`
20. `demo-wave2-py`
21. `demo-wave2-py-sup`
22. `demo-wave2-js`
23. `demo-wave2-js-sup`
24. `demo-wave2-bundle-py`
25. `demo-wave2-bundle-js`
26. `demo-wave2-config`
27. `demo-cli`
28. `demo-wrap-c`
29. `demo-wrap-py`
30. `demo-two-bundle`
31. `demo-ops-status`
32. `demo-ops-graph`
33. `demo-host-deploy`
34. `demo-ops-header`
35. `cargo-deny`
36. `ctest-stage4`
37. `cmake-smoke`
38. `embed-parity`
39. `gate-abi`
40. `abi-v4-door`
41. `capability-ledger`
42. `gate-agents`
43. `gate-rules`
44. `spec-trace`
45. `commit-shape`
46. `gate-docs`
47. `check-promises`
48. `numbering`
49. `doc-recon`
50. `ruling-evidence`
51. `entry`
52. `license`
53. `agent-lint`
54. `provenance`
55. `lane-table`
56. `wire-parity`
57. `gate-mcp`
<!-- END:ci-gates -->
