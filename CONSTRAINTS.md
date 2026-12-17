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

1. `lock-freshness`
2. `fmt`
3. `clippy`
4. `test`
5. `msrv`
6. `gate-i18n`
7. `gate-i18n-selftest`
8. `selftests`
9. `skill-lint`
10. `abs-paths`
11. `book-check`
12. `regen-fdset`
13. `demo-stage1`
14. `demo-stage2`
15. `demo-stage4-m1`
16. `demo-stage4-m2`
17. `demo-stage5-n2`
18. `demo-rs-examples`
19. `demo-wave2-reader`
20. `demo-wave2-clock`
21. `demo-wave2-py`
22. `demo-wave2-py-sup`
23. `demo-wave2-js`
24. `demo-wave2-js-sup`
25. `demo-wave2-bundle-py`
26. `demo-wave2-bundle-js`
27. `demo-wave2-config`
28. `demo-cli`
29. `demo-script-lifecycle`
30. `demo-wrap-c`
31. `demo-wrap-py`
32. `demo-two-bundle`
33. `demo-ops-status`
34. `demo-ops-graph`
35. `demo-host-deploy`
36. `demo-ops-header`
37. `demo-ops-record`
38. `demo-ops-replay`
39. `demo-ops-bridge`
40. `cargo-deny`
41. `credential-filenames`
42. `leaks`
43. `ctest-stage4`
44. `cmake-smoke`
45. `embed-parity`
46. `gate-abi`
47. `abi-v4-door`
48. `capability-ledger`
49. `gate-agents`
50. `gate-rules`
51. `spec-trace`
52. `commit-shape`
53. `gate-docs`
54. `feature-gallery`
55. `tutorial-citations`
56. `check-promises`
57. `numbering`
58. `doc-recon`
59. `ruling-evidence`
60. `entry`
61. `license`
62. `agent-lint`
63. `check-quotas`
64. `status-size`
65. `memory-index`
66. `scripts-lint`
67. `rules-lint`
68. `generated-tracked`
69. `check-manifest`
70. `provenance`
71. `lane-table`
72. `wire-parity`
73. `gate-mcp`
<!-- END:ci-gates -->
