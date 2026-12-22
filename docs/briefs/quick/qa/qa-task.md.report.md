Result: partial
Files: tests/compiler/tests/perfgate_baseline.nika
Commit: tests: perfgate_baseline prints the gate's stderr when a gate call printed nothing
Body: The short checks of 309b1663 were red once on the `--only rust` call: empty stdout, exit 1. It did not recur; the next failure now says why.
Pushed: local d4ea2330e67fd416d20320f3100effeae9b18ea0
Tests: perfgate_baseline ok; the driver's 116-test batch twice 116/116; perfgate solver_ release_rows with NIKAIA_CACHE_LIMIT=1M three times 12/12; pre-push
Gate: green
Deviation: the red step's cause is not found, only a diagnostic is committed
Found: tests/compiler/tests/perfgate_baseline.nika fails intermittently (short checks of 309b1663, 2026-12-22, `nikaia test --filter commit --filter perfgate --filter kani --filter solver_ --filter prover_ --filter bounds_ --filter std_contracts_hand_` in tests/compiler): the call `gate(nikaia, repo, work, "only rust", ["--only", "rust"], false)` printed nothing and exit 1 where `Perf: basis callgrind-x86_64`, `PERF b.rust 407 400 +1.75 over 1.5%`, `Perf: red b.rust`, exit 1 is expected; not reproduced since, cause unknown (suspected: `nikaia run` itself failing under the 2G test cache just after a prune; the check is the stderr the test now prints)
Needs: none
Changelog: none
Issue: complete
Friction: the failed test kept no stderr, so the one red run could not be diagnosed
Disk freed: removed target/qa-cache (531 MB)
Reviewed: 6f5ab49d73ad2d182785de554a5bbb0fe2293007a53d192d58a7c09927fc27ac
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
