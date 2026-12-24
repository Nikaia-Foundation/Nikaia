Result: done
Files: crates/nikaia/src/comptime_run.rs crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/contracts/mod.rs tests/compiler/tests/several_comptimes_of_one_file_each_get_their_own_value.nika tests/compiler/tests/several_comptimes_of_one_file_each_get_their_own_value.stdout
Commit: A file's comptimes share the program's two digests instead of printing it whole per value
Body: Traced: comptime_run::compute made a ComputeHost per value, whose program (printed_hash) and sources (value_key's named_print of every file) OnceCells were thus rebuilt per value, about 1.3 s of the ~1.8 s each value cost, on the cache-hit path too. Now one ProgramKeys per Checker (a file's check; its files do not change) is handed through check::Host into compute; computed_literal passes a fresh one. What is hashed is unchanged. Rust added (host adapter over Debug printing, for #557/#125): the ProgramKeys struct and its passing.
Fixes: #4211
Tests: new several_comptimes_of_one_file_each_get_their_own_value both settings ok (passes on the unfixed compiler too: it pins that four comptimes of one file sharing the digests still each get their own value; speed is not a suite check); a_comptime_option_crosses, a_comptime_parameter_gets_a_copy_per_value, a_new_source_beside_the_others_is_built ok; cargo test --lib comptime_run:: ok; clippy, fmt, pre-push green. Measured 2026-12-20, warm lower-std --sysroot on a copy of 438922f99 with the values forced to miss (rustc output cached): check emit_sums.nika 6.16 s / 5.73 s on 438922f99, 3.52 s / 3.53 s with this change
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Faster comptime: the comptimes of one file now share the program's digests; checking emit_sums.nika takes 3.5 s instead of 6 s when its three values miss the cache
Issue: wrong I7: the per-binding rustc run costs ~0.4 s (0 when its program text is cached); the cost was value_key and remembered_key printing the whole program (11.8 MB of source) again for each value, ~1.3 s per value
Comment: #4211 What is left of check emit_sums (about 3.5 s with a miss, warm) is each value's own sub-program: drop_readers over every file (9548 calls, 1.09 s over 8 values) and derived (0.58 s); sharing that across a file's values is the #3607-style batching the issue ruled out for now
Friction: callgrind on lower-std never reached emit_sums in 1 h (the panics ledger alone took 2821 s under valgrind), and gdb SIGSTOP sampling gave 2 samples per run; an env-gated drop-guard timer in a scratch build is what measured it
Disk freed: 201M scratch (sysroot copy, instrumented binary); target/nikaia-project-tests 598M, / 40G free of 252G, no new cache entry over 100 MB
Reviewed: ba4b92dd09159dc5d1d355d3f7d979cbf2f13737737d22c35f6c6bc60b59d24d
Pushed: local 5f981b57f279598e8935b70522634c16c34e12e2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
