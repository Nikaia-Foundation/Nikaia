Result: done
Body: 01b694a5 the prover reads `x == null`/`x != null` of an optional `let` through a 0/1 flag `x.null` (prover_scope `null_of`, prove_terms `null_compared`, prover_walk `prover_null_bound`/`prover_null_fact`): bound from `null`, a whole number, a followed optional or an `if` of them, and narrowed past `if x == null`/`!= null`; parameters and `let mut` optionals stay unread on purpose (no new preconditions). 4ef84958 renames D6's entry binding to `_sized_len_at_entry`: every fully proved `sized` iterator drew rustc's "Unused variable" warning (old binary too), now pinned by empty .stderr files.
Fixes: #3870
Pushed: local 4ef84958
Tests: new a_null_comparison_the_prover_reads_is_proved (prints 3 / 4 0), a_null_comparison_that_may_fail_is_refused (NK1300), a_sized_iterator_proves_a_computed_optional (2 1 0): all three NK1300 on the unfixed binary 28fe51cb; a_sized_iterator_proves_its_three_claims.stderr (empty) fails on 28fe51cb with the warning; `nikaia test --filter null --filter option --filter prover --filter sized` 172 passed; clippy clean; lower-std fixpoint stable; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The prover reads `x == null` and `x != null` of an optional `let` (bound from `null`, a whole number, another followed optional or an `if` of them, and past an `if` on it), so a `sized` `next` handing back a computed optional proves ADR-iterator-v2 D6 claim 3; a fully proved `sized` iterator no longer draws an unused-variable warning (#3870).
Issue: complete
Friction: `nikaia fmt` on prover_walk.nika/prover_scope.nika rewrites dozens of untouched hunks (closing-brace indentation of multi-line conditions), so the committed files are not fmt-stable; I re-applied only my hunks by hand.
Disk freed: none; target/nikaia-project-tests 2.5G, / 27G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
