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
31. `demo-rs-scaffold`
32. `demo-external-hosts`
33. `demo-wrap-c`
34. `demo-wrap-cpp`
35. `demo-wrap-js`
36. `demo-wrap-py`
37. `demo-two-bundle`
38. `demo-ops-status`
39. `demo-ops-graph`
40. `demo-host-deploy`
41. `demo-ops-header`
42. `demo-ops-record`
43. `demo-ops-replay`
44. `demo-ops-logs-config`
45. `demo-ops-bridge`
46. `demo-composed`
47. `cargo-deny`
48. `credential-filenames`
49. `leaks`
50. `ctest-stage4`
51. `cmake-smoke`
52. `embed-parity`
53. `gate-abi`
54. `abi-v4-door`
55. `capability-ledger`
56. `gate-agents`
57. `gate-rules`
58. `spec-trace`
59. `commit-shape`
60. `gate-docs`
61. `feature-gallery`
62. `tutorial-citations`
63. `api-reference`
64. `check-promises`
65. `numbering`
66. `doc-recon`
67. `ruling-evidence`
68. `entry`
69. `license`
70. `agent-lint`
71. `check-quotas`
72. `status-size`
73. `memory-index`
74. `scripts-lint`
75. `rules-lint`
76. `generated-tracked`
77. `check-manifest`
78. `provenance`
79. `lane-table`
80. `wire-parity`
81. `gate-mcp`
<!-- END:ci-gates -->
