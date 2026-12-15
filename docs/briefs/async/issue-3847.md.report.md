Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/prover_state.nika crates/nikaia-compiler/src/project_check.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/prover_state.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_iterator_resumes_only_after_it_moved_on.nika tests/compiler/tests/an_iterator_resumes_only_after_it_moved_on.stderr tests/compiler/tests/a_sized_iterator_resumes_when_its_length_falls.nika tests/compiler/tests/a_sized_iterator_resumes_when_its_length_falls.stdout tests/compiler/tests/a_sized_iterator_resumes_only_when_its_length_falls.nika tests/compiler/tests/a_sized_iterator_resumes_only_when_its_length_falls.stderr
Commit: `resumes(…)` is proved: a resumable throw needs progress (NK1300, ADR-iterator-v2 D9)
Body: In the `next` of an `impl Iterator … resumes(…)`, the prover ties each written whole-number field of `self` to its entry value. Each `throw` of a named error (a value it cannot name counts as one) is then a claim: some field differs from its entry value, or, with `sized`, the `len()` body read over the fields is one less. An unproved claim is NK1300 at the throw, and stays an error under `unproved-claims = "warn"`, since nothing checks it at run time. Claimed: `throw` statements and nested throws; an error a call propagates is not claimed.
Fixes: #3847
Tests: the 3 new tests and the #3832 tests (an_iterator_resumes_after_a_named_error, an_iterator_resumes_only_what_next_throws, a_loop_catch_opens_a_step_that_throws_one_error, a_walk_of_standard_input_resumes_after_a_step_times_out) pass with --both-settings; the old compiler ran both refused tests clean (Stuck loops printing `again` for ever; the sized one prints `3 again 0`); pre-push green, expectations green (866); lower-std at its fixpoint
Gate: green
Deviation: To build 4 has nothing to prove: std has no `impl Iterator … resumes(…)` in Nikaia (ByteStream/TimedByteStream resume through std.contracts, not by a head word), so std's line walk (D7) is not proved by this rule.
Found: Only the last word of an iterator impl's head may be a bare word; any word after `sized` or `ends` does not parse. Run on HEAD (old binary): `impl Iterator for Countdown sized resumes(Hiccup::Again) {` gives "Didn't expect `resumes` here."; `ends sized resumes(Hiccup::Again)` gives "Didn't expect `sized`"; `sized ends` gives "Didn't expect `ends`"; `ends resumes(Hiccup::Again)` gives "Didn't expect `resumes`". It should parse: ADR-iterator-v2 D3 says "in any order, each at most once; `resumes(…)` may stand among them", with `impl Iterator for Lines replays ends sized` as its example. `resumes(Hiccup::Again) sized` parses. Suspected cause: `not(ident)` after the bare words in rule `impl_word` (crates/nikaia/src/parser/mod.rs:1306-1308); a probe of `replays ends` would settle it.
Needs:
Changelog: `resumes(…)` is proved, never believed: a throw of a resumable error in `next` must leave a field of `self` changed (with `sized`: `len()` one less), else NK1300 (ADR-iterator-v2 D9).
Issue: met I1-I13; To build 4 assumed a std `resumes` impl in Nikaia that does not exist.
Owner:
Comment: #3847 D6's own step proof for `sized` (each `next` returning an element makes `len()` one less) is still not built: a `sized` Countdown whose `next` never decrements checks clean today; only resumable throws are proved here.
Friction: `nikaia fmt` on prover_walk.nika and prover_state.nika rewrote about 250 lines of HEAD that were not fmt-clean (e.g. ProverState's `through_loops` block); I undid that and kept only my hunks.
Disk freed: none (cache 2.2G, disk 33G free of 252G; no new entry over 100 MB)
Reviewed: 102fd5b688cf583cce90f1a70f00d74089ab7bf2645e2e6de3cdf6ca2fad5fd5
Pushed: local 98f894ec13f6d82af739ac48b102149c1fa40d75
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-15: accepted; std has no Nikaia `resumes` impl yet, so To build 4 had nothing to prove; D6's `sized` claims are filed as #3860.
