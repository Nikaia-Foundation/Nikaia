Result: done
Files: crates/nikaia-compiler/src/comptime_tree.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_comptime_run_leaves_out_a_file_of_only_imports.nika tests/compiler/tests/a_comptime_run_leaves_out_a_file_of_only_imports.stdout tests/compiler/tests/a_comptime_run_leaves_out_a_file_of_only_imports.stderr
Commit: A build-time run derives and lowers only the units its value reaches and its own
Body: comptime_computed narrows the run's units after keep_items to `here` plus each unit that keeps a piece other than a `use` line (new ComptimePiece.import, comptime_unit_carries); `here` is re-indexed (`entry`), and unit_refs/derived and comptime_driven take the narrowed list. Nameless pieces found besides `use`: `extern` blocks (their declarations are package entries, ledger_items.nika) and a nameless `fn`; both keep their unit. reach marks, value key and the D2 rule are unchanged; lower-std left every other lowered file byte for byte the same. Measured: cold `lower-std --sysroot` on a HEAD (0ff8403fe) archive copy, NIKAIA_LOWER_TIMES=1, each value forced to miss by an unreached `fn m4202_N` appended to the copy's emit_sums.nika, interleaved: `check emit_sums.nika` 15.640 s and 15.824 s on $NIKAIA_OLD, 6.062 s and 6.931 s on the new binary (4.2-4.4 s when the values hit the cache); `files` wall 44.4/45.5 s before, 41.5/45.2 s after.
Fixes: #4202
Pushed: local 0601051e014c9c754e53263d64179177546cb95f
Tests: tests/compiler, every *comptime* test plus the new one, 38 passed on the new binary (new test passes on $NIKAIA_OLD too: it guards the behaviour, the gain is a cost); lower-std fixpoint clean (only lowered/comptime_tree.rs, lowered.rs and nikaia.proofs move); cargo clippy --all-targets -D warnings clean; pre-push green (expectations 966)
Gate: green
Deviation: `others`/`host.by_package` still take every unit, not the narrowed list: comptime_shipped_disagreement compares a dependency's shipped ledger whole before the reach (ADR-321 D8), and narrowing it would stop refusing a disagreement in an unreached function.
Found: `check emit_sums.nika` stays the slowest file check of a cold lower-std after #4202 (6.1-6.9 s with its three `comptime`s missing the value cache, 4.2-4.4 s when they hit, next bounds_walk.nika 3.3 s, measured on a 0ff8403fe archive copy with NIKAIA_LOWER_TIMES=1), so about 2-2.6 s of the three build-time runs is left; cause unknown (1 s gdb samples were too coarse to split it); suspected: the per-binding run itself (host.run_comptime, value_key) or the three runs instead of one per file (the #3607-style batching the issue ruled out for now)
Needs: none
Changelog: none
Issue: wrong I5: the 20.834 s figure was not reproducible here, and the setup does not say how to force a miss: the value key holds the printed sources, so a comment does not change it and the old binary hits the user cache (4.2 s); a code change in the copy does (15.6 s)
Owner: none
Comment: none
Friction: none
Disk freed: scratch HEAD copy and binary copy deleted; target/nikaia-project-tests 598M, / 45G free (36% used), no new cache entry over 100 MB
Reviewed: 5a2339201af01e18fcb7cf19951a154521e84648c0db0e3fe981fd43fbac89e6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
