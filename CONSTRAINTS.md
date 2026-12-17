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
30. `demo-install-root`
31. `demo-wrap-c`
32. `demo-wrap-py`
33. `demo-two-bundle`
34. `demo-ops-status`
35. `demo-ops-graph`
36. `demo-host-deploy`
37. `demo-ops-header`
38. `demo-ops-record`
39. `demo-ops-replay`
40. `demo-ops-logs-config`
41. `demo-ops-bridge`
42. `demo-composed`
43. `cargo-deny`
44. `credential-filenames`
45. `leaks`
46. `ctest-stage4`
47. `cmake-smoke`
48. `embed-parity`
49. `gate-abi`
50. `abi-v4-door`
51. `capability-ledger`
52. `gate-agents`
53. `gate-rules`
54. `spec-trace`
55. `commit-shape`
56. `gate-docs`
57. `feature-gallery`
58. `tutorial-citations`
59. `check-promises`
60. `numbering`
61. `doc-recon`
62. `ruling-evidence`
63. `entry`
64. `license`
65. `agent-lint`
66. `check-quotas`
67. `status-size`
68. `memory-index`
69. `scripts-lint`
70. `rules-lint`
71. `generated-tracked`
72. `check-manifest`
73. `provenance`
74. `lane-table`
75. `wire-parity`
76. `gate-mcp`
<!-- END:ci-gates -->
