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
34. `demo-wrap-py`
35. `demo-two-bundle`
36. `demo-ops-status`
37. `demo-ops-graph`
38. `demo-host-deploy`
39. `demo-ops-header`
40. `demo-ops-record`
41. `demo-ops-replay`
42. `demo-ops-logs-config`
43. `demo-ops-bridge`
44. `demo-composed`
45. `cargo-deny`
46. `credential-filenames`
47. `leaks`
48. `ctest-stage4`
49. `cmake-smoke`
50. `embed-parity`
51. `gate-abi`
52. `abi-v4-door`
53. `capability-ledger`
54. `gate-agents`
55. `gate-rules`
56. `spec-trace`
57. `commit-shape`
58. `gate-docs`
59. `feature-gallery`
60. `tutorial-citations`
61. `check-promises`
62. `numbering`
63. `doc-recon`
64. `ruling-evidence`
65. `entry`
66. `license`
67. `agent-lint`
68. `check-quotas`
69. `status-size`
70. `memory-index`
71. `scripts-lint`
72. `rules-lint`
73. `generated-tracked`
74. `check-manifest`
75. `provenance`
76. `lane-table`
77. `wire-parity`
78. `gate-mcp`
<!-- END:ci-gates -->
