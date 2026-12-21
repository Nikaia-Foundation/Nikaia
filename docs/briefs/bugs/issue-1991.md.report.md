Result: done
Files: crates/nikaia-std/src/compiler/check_boundary.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_boundary.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_text_field_of_a_lent_let_is_bound_as_a_view.nika tests/compiler/tests/a_text_field_of_a_lent_let_is_bound_as_a_view.stdout packages/logic/src/sv_lemma.nika
Commit: A String field read off a let over a place or a for's element is bound as a view
Body: The let gate of check_core_stmt_let exempted only a String place of a ref parameter (#839) from being handed over; the new CheckState::a_place_of_a_lent_let (check_boundary.nika) also exempts a field of a name lent_here (a let over a place, a for's element) that the body does not change, so `let m = t.name` is a view as Part I 6.5 says; the drop-on-clone in sv_lemma_formula (packages/logic) goes with it.
Fixes: #1991
Tests: new tests/compiler/tests/a_text_field_of_a_lent_let_is_bound_as_a_view (failed on $NIKAIA_OLD: 3x NK2106 at lines 17, 18, 25; passes --both-settings); tests/compiler filters lent 130, view 263, text_field 7, for_ 55 and the 3 NK2106 .stderr tests all ok; logic test "non-linear terms are abstracted and refined with lemmas" ok; logic builds with no error; lower-std fixpoint clean; clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `let` over a `String` field of a view (`let t = defs[i]`, `for t in defs`) is a view of that field, as one through a `ref` parameter is: `let m = t.name` compiles without `.clone()` (#1991).
Issue: ok; the issue's "same over a ref parameter compiles" held only where the callee's parameter also gets owned text (an either parameter, ADR-282 D14): `let m = t.name` read only by a method or handed to a parameter given views only already compiled on the old binary
Owner: none
Comment: #1987 the I7 point the triage named is #1987's own: #1991 was a checker gap in the let gate (check_core_stmt_let accepted only a ref parameter's String place), fixed by the commit that says Fixes #1991
Friction: none
Disk freed: none; target/nikaia-project-tests 557M, / 18G free of 252G, no new cache entry over 100 MB
Reviewed: 4cfb83b7fed537740b853eba19b5c9e79f45400d9ba9c0516d6ebafc8617b06b
Pushed: local 91a09e657409d602be827d4a648dc1806b871600
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
