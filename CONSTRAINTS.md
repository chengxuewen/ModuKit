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
29. `demo-wrap-c`
30. `demo-wrap-py`
31. `demo-two-bundle`
32. `demo-ops-status`
33. `demo-ops-graph`
34. `demo-host-deploy`
35. `demo-ops-header`
36. `demo-ops-record`
37. `demo-ops-replay`
38. `demo-ops-bridge`
39. `cargo-deny`
40. `credential-filenames`
41. `leaks`
42. `ctest-stage4`
43. `cmake-smoke`
44. `embed-parity`
45. `gate-abi`
46. `abi-v4-door`
47. `capability-ledger`
48. `gate-agents`
49. `gate-rules`
50. `spec-trace`
51. `commit-shape`
52. `gate-docs`
53. `feature-gallery`
54. `tutorial-citations`
55. `check-promises`
56. `numbering`
57. `doc-recon`
58. `ruling-evidence`
59. `entry`
60. `license`
61. `agent-lint`
62. `check-quotas`
63. `status-size`
64. `memory-index`
65. `scripts-lint`
66. `rules-lint`
67. `generated-tracked`
68. `check-manifest`
69. `provenance`
70. `lane-table`
71. `wire-parity`
72. `gate-mcp`
<!-- END:ci-gates -->
