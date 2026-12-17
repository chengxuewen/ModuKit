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
40. `demo-ops-bridge`
41. `cargo-deny`
42. `credential-filenames`
43. `leaks`
44. `ctest-stage4`
45. `cmake-smoke`
46. `embed-parity`
47. `gate-abi`
48. `abi-v4-door`
49. `capability-ledger`
50. `gate-agents`
51. `gate-rules`
52. `spec-trace`
53. `commit-shape`
54. `gate-docs`
55. `feature-gallery`
56. `tutorial-citations`
57. `check-promises`
58. `numbering`
59. `doc-recon`
60. `ruling-evidence`
61. `entry`
62. `license`
63. `agent-lint`
64. `check-quotas`
65. `status-size`
66. `memory-index`
67. `scripts-lint`
68. `rules-lint`
69. `generated-tracked`
70. `check-manifest`
71. `provenance`
72. `lane-table`
73. `wire-parity`
74. `gate-mcp`
<!-- END:ci-gates -->
