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
4. `unsafe-safety`
5. `test`
6. `msrv`
7. `gate-i18n`
8. `gate-i18n-selftest`
9. `selftests`
10. `skill-lint`
11. `abs-paths`
12. `book-check`
13. `book-toc`
14. `regen-fdset`
15. `demo-stage1`
16. `demo-stage2`
17. `demo-stage4-m1`
18. `demo-stage4-m2`
19. `demo-stage5-n2`
20. `demo-rs-examples`
21. `demo-wave2-reader`
22. `demo-wave2-clock`
23. `demo-wave2-py`
24. `demo-wave2-py-sup`
25. `demo-wave2-js`
26. `demo-wave2-js-sup`
27. `demo-wave2-bundle-py`
28. `demo-wave2-bundle-js`
29. `demo-wave2-config`
30. `demo-cli`
31. `demo-script-lifecycle`
32. `demo-install-root`
33. `demo-rs-scaffold`
34. `demo-external-hosts`
35. `demo-wrap-c`
36. `demo-wrap-cpp`
37. `demo-wrap-js`
38. `demo-wrap-py`
39. `demo-two-bundle`
40. `demo-ops-status`
41. `demo-ops-graph`
42. `demo-host-deploy`
43. `demo-ops-header`
44. `demo-ops-record`
45. `demo-ops-replay`
46. `demo-ops-logs-config`
47. `demo-ops-bridge`
48. `demo-composed`
49. `cargo-deny`
50. `credential-filenames`
51. `leaks`
52. `ctest-stage4`
53. `cmake-smoke`
54. `embed-parity`
55. `gate-abi`
56. `abi-v4-door`
57. `capability-ledger`
58. `gate-agents`
59. `gate-rules`
60. `spec-trace`
61. `commit-shape`
62. `gate-docs`
63. `feature-gallery`
64. `tutorial-citations`
65. `api-reference`
66. `check-promises`
67. `numbering`
68. `doc-recon`
69. `doc-facts`
70. `ruling-evidence`
71. `entry`
72. `license`
73. `agent-lint`
74. `check-quotas`
75. `status-size`
76. `memory-index`
77. `scripts-lint`
78. `rules-lint`
79. `generated-tracked`
80. `check-manifest`
81. `provenance`
82. `lane-table`
83. `wire-parity`
84. `gate-mcp`
<!-- END:ci-gates -->
