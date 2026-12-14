Result: done
Files: crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/check_expect.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/check_refusals.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs crates/nikaia-std/src/compiler/lowered/check_expect.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/check_refusals.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_written_ref_at_a_way_out_is_refused.nika tests/compiler/tests/a_written_ref_at_a_way_out_is_refused.stderr tests/compiler/tests/own_text_where_a_from_result_is_declared.nika tests/compiler/tests/own_text_where_a_from_result_is_declared.stderr
Commit: A written `ref` at a `return` or last value is NK1137; NK1104 for own text under a `from` result offers a view of the source or dropping `from`
Body: (2) `return ref s` / tail `ref s` is NK1137 everywhere (new `a_way_out_writes_no_reference`, check_refusals.nika; called in check_core_returns and check_function_tail_checks), not only for a view of the subject; it reached rustc as NK1343 in a trait impl with `-> String from a`, and the refused `return` is not type-asked again. (1) expect_type (check_expect.nika): a `returns` mismatch of owned text into a result written `from a` now helps "Hand back a view of `a`, or drop `from a` from the declaration (and from the trait's, where it implements one) so the result is a `String` of its own." instead of "Write `String` without `ref`". Both ways out probed: dropping `from a` in trait and impl runs (`xb`), `return a.trim()` runs (`a`).
Fixes: #1484
Tests: new tests/compiler a_written_ref_at_a_way_out_is_refused and own_text_where_a_from_result_is_declared green --both-settings, both fail on $NIKAIA_OLD (trait `ref s` cases accepted; old help); it views_handed_back:: result_source:: borrowed_subject:: lending:: text_tiers:: views_kept:: 165 passed; pre-push green incl. expectations (858 tests); lower-std fixpoint unchanged; clippy not run (only lowered Rust changed)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `ref` written at a `return` or a function's last value is refused (NK1137) everywhere, where a trait impl with a `from` result reached an internal error; text of its own handed back under `-> String from a` gets a help that offers a view of `a` or dropping `from a`.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 1.7G, / 50G free; new cache entry over 100 MB: rlib/df8bcfe6 556 MB
Reviewed: 064366609934e28999aeaab011a5f789761315a0a551dfe54e8bd9780ac0ef5a
Pushed: local 60ec0cfca4259e9d8e4bd9d0fe119d3e13e07ac6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
