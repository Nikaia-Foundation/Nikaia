Result: done
Files: tests/compiler/tests/a_caught_error_with_a_computed_default_is_proved_once.nika tests/compiler/tests/a_caught_error_with_a_computed_default_is_proved_once.stdout
Commit: Test: a caught error's field with a computed option default is proved once
Body: The Found already passes on develop: the caught error.offset half was fixed by 5e814c1e9 ("The ledger checks the units again against the error sets throws gives before the panics proof", Part of #3091, test a_caught_error_field_is_proved_once) and the computed `limits` default half by c0268e016 ("A computed option default is evaluated before the panics proof", Fixes #3092), which pinned only the output. Probe: `cd benches/lowering; NIKAIA_CACHE_DIR=C NIKAIA_PROVER_COUNTS=1 target/fast/nikaia lower --no-cache -o /tmp/m.rs src/main.nika` prints "1 units walked through loops" with a warm cache (ADR-prover-loops-v1 D16: one proof per unit), the same for `nikaia check src/main.nika`. A cold cache prints 2: a gdb watchpoint on bounds::WALKED and a dump of each question showed the first walk is the build-time program that computes `default_limits()` (comptime_run ComputeHost::derived -> infer_package_with, a unit of 88 items, not the file's 161), a separate unit with its own question, so each unit is proved once. The new test lowers the bench's shape twice with one cache and pins the second count at 1; with ledger_evaluate_defaults moved back after infer_panics in lowered/ledger_items.rs (by hand, restored) it printed 2.
Fixes: #3091
Tests: new a_caught_error_with_a_computed_default_is_proved_once green with --both-settings; failed (2 units walked) on the unfixed order; no compiler source changed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #3092 Pinned by tests/compiler/tests/a_caught_error_with_a_computed_default_is_proved_once (walk count, not only output), which fails with ledger_evaluate_defaults after infer_panics.
Friction: none
Disk freed: scratch caches under /tmp/claude/issue-3091 removed; target/nikaia-project-tests absent, / 52G free, no new cache entry over 100 MB
Reviewed: 2d437ca85af79d0612b167b335f57e408794afdd57ed9128981d1b8e1c3383cc
Pushed: local 07930c15484a2129c69f73753b73d79ca1dfa871
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
