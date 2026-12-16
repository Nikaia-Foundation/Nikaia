Result: done
Files: crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/element_field_in_tuple.nika tests/compiler/tests/element_field_in_tuple.stderr
Commit: check: a field of a list's element put into a tuple no view slot lends is NK1131
Body: `an_element_given_away` (check_takes.nika) peeled a field off a list element only for "stored in"/"passed to" (#3320), so `(1, ns[0].raw)` lowered as a move out of `&` (rustc NK1343). It now peels for "put into a tuple" too, but holds that NK1131 in `flow.element_parts_in_tuples` until the body ends (`element_parts_in_tuples_said`, called in check_function beside `failing_cleanups_said`): a part a view slot lent (`lent_reads`, `text_parts`, `nullable_args`: `(i64, ref String)` let, `ref` tuple parameter, match on a text literal) stays allowed, as before.
Fixes: #3516
Tests: new tests/compiler/tests/element_field_in_tuple (--both-settings green; on the unfixed compiler 94b77e56f it failed with NK1343 "cannot move out of a shared reference"); element_field_given_away green; --filter tuple 102/102, --filter element 133/133; 16-shape probe matrix: the 6 move shapes now NK1131, the 10 view/copy/clone shapes print as before; lower-std fixpoint clean (no new refusal in std or the compiler); clippy -D warnings clean; pre-push green, expectations green (907)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a field of a list's element put into a tuple that keeps it (`es.push((1, ns[0].raw))`, `let t = (1, ns[0].raw)`) is refused with NK1131 and a `.clone()` help, as the whole element `(1, ns[0])` is, instead of an internal compiler error (NK1343); under a tuple slot that declares a view it is still lent.
Issue: wrong I5: the issue expects `abc def`, but the rules give NK1131 with `ns[0].raw.clone()` help (#1404/#3320: `(1, ns[0])` and `E { v: ns[0].raw }` are NK1131 today); wrong I7: the cause was not text_tiers but check_takes.nika `an_element_given_away`, which did not peel fields for "put into a tuple" (check_core_tuple's `hands_over`)
Friction: `nikaia fmt` from the HEAD binary reformats untouched lines of check_takes.nika and check_function.nika on develop (e.g. `|| ... {` continuation bodies dedented), so fmt on a changed file drags in unrelated hunks; I reapplied my edits on HEAD's text by hand (pre-push fmt green)
Disk freed: none (cache target/nikaia-project-tests 2.0G, / 4.6G free of 252G, no new cache entry over 100 MB)
Reviewed: 5598ae05a710d04ac556123f581c2cf8d9a282b6a15d76553c5ffefe93761d43
Pushed: local 495f5347677169955b45c5825517db4b1768795c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
