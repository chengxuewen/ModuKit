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
12. `book-toc`
13. `regen-fdset`
14. `demo-stage1`
15. `demo-stage2`
16. `demo-stage4-m1`
17. `demo-stage4-m2`
18. `demo-stage5-n2`
19. `demo-rs-examples`
20. `demo-wave2-reader`
21. `demo-wave2-clock`
22. `demo-wave2-py`
23. `demo-wave2-py-sup`
24. `demo-wave2-js`
25. `demo-wave2-js-sup`
26. `demo-wave2-bundle-py`
27. `demo-wave2-bundle-js`
28. `demo-wave2-config`
29. `demo-cli`
30. `demo-script-lifecycle`
31. `demo-install-root`
32. `demo-rs-scaffold`
33. `demo-external-hosts`
34. `demo-wrap-c`
35. `demo-wrap-cpp`
36. `demo-wrap-js`
37. `demo-wrap-py`
38. `demo-two-bundle`
39. `demo-ops-status`
40. `demo-ops-graph`
41. `demo-host-deploy`
42. `demo-ops-header`
43. `demo-ops-record`
44. `demo-ops-replay`
45. `demo-ops-logs-config`
46. `demo-ops-bridge`
47. `demo-composed`
48. `cargo-deny`
49. `credential-filenames`
50. `leaks`
51. `ctest-stage4`
52. `cmake-smoke`
53. `embed-parity`
54. `gate-abi`
55. `abi-v4-door`
56. `capability-ledger`
57. `gate-agents`
58. `gate-rules`
59. `spec-trace`
60. `commit-shape`
61. `gate-docs`
62. `feature-gallery`
63. `tutorial-citations`
64. `api-reference`
65. `check-promises`
66. `numbering`
67. `doc-recon`
68. `doc-facts`
69. `ruling-evidence`
70. `entry`
71. `license`
72. `agent-lint`
73. `check-quotas`
74. `status-size`
75. `memory-index`
76. `scripts-lint`
77. `rules-lint`
78. `generated-tracked`
79. `check-manifest`
80. `provenance`
81. `lane-table`
82. `wire-parity`
83. `gate-mcp`
<!-- END:ci-gates -->
