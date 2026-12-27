Result: done
Files: docs/decision-2383-memory.md
Commit: decision-2383: the bumpalo row's figure from the corrected perf baseline
Body: The paper quoted binary-trees.rust's baseline count 275,393,182, which perfgate had counted twice; it now quotes the re-recorded 141,858,267 (2026-12-21, f17fee56) and says why it changed. No other page under website/, guide/, docs/ or README.md quotes a baseline figure (grep of every old row count). Earlier commits: "perfgate: sum one totals line per callgrind file, not summary and totals both" (f17fee56) and "perf.baseline: re-record the callgrind counts after the double count's fix; nothing got faster" (b0b92e59).
Fixes: #2904
Pushed: local a19d2db7a1d29980ebf960b914377fe06ddaabda
Tests: perfgate_baseline passes, and fails on the unfixed perfgate.nika (stand-in valgrind now writes summary: and totals: as callgrind does); Done when: a one-row baseline `{fast nikaia} check --bounds scripts/gate.nika` under perfgate counted 1,029,614,892 = the totals: line of its callgrind file, and two single `valgrind --tool=callgrind --branch-sim=yes` runs of the same command gave 1,029,517,869 and 1,029,598,324 (0.01 % run-to-run); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: perfgate counts each callgrind run once: it summed both the summary: and totals: lines, so every callgrind count in benches/perf.baseline was twice the real count; the baseline is re-recorded (no row raised, every digest unchanged)
Issue: wrong I5: not every row was doubled; check.gate (1361648687, odd) was set by hand from a single callgrind run in 5cc2e204a, so halving every value would have put that row 34 % below its real count; re-measuring with --bless, as To build says, was needed
Comment: none
Friction: perfgate's --baseline refuses a path outside the checkout (`/tmp/... is not a relative path below the working directory`), so a scratch one-row baseline has to go under target/
Disk freed: 2.4G (target/release and target/perfgate, made by this run's bless); target/nikaia-project-tests 433M, / 45G free
Reviewed: 0d04b5e74b30446877a485981b3b5b7e5621f71e453296c1f88cd2372d0ce92f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
