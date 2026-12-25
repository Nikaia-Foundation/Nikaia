Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/check_texts.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_flow.rs crates/nikaia-std/src/compiler/lowered/check_texts.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_catch_of_a_tuple_of_text_and_a_number_builds_its_text.nika tests/compiler/tests/a_catch_of_a_tuple_of_text_and_a_number_builds_its_text.stdout
Commit: check: a catch fallback of a tuple of text and a number builds its text as its own
Body: Before this fix, `async { (async load("long"), async count("a")) } catch { ("x", zero) }` over a guarded `(String, i64)` was refused NK1103, and so was `pair(n) catch { ("z", 7) }` over any call. The cause: `text_literal` builds a tuple literal's text only when every part is text. The new `tuple_text_parts` (check_texts.nika) builds each text literal part and keeps the found type of the other parts. `check_core_flow_try_catch` now uses it for the handler's tail.
Fixes: #3281
Pushed: local 1fd10dd1a75e7e84c070446aad56c9b7049659e0
Tests: the new tests/compiler test failed on the unfixed tree ($NIKAIA_OLD, 2d33d6ee9) with 5x NK1103 and passes on both settings now; `--filter catch` 53 passed; the touched tuple tests pass one at a time, but a batch `--filter tuple` showed 6 "settings disagree" failures that did not reproduce singly; pre-push green; lower-std fixpoint stable, lowered/ clean.
Gate: green
Deviation: none
Found: An out-of-range number literal in a tuple or a catch fallback reaches rustc instead of the checker: `let t: (i64, u8) = (1, 300)` gives NK1343 (rustc), as do `fn small(n: i64) -> (i64, u8) throws { ... }; let a = small(5) catch { (2, 300) }` and `fn one(n: i64) -> u8 throws { ... }; let b = one(5) catch { 300 }`. All three fail on HEAD 1fd10dd1. Expected: NK1116, as for `let x: u8 = 300` (ADR-285 D24). Cause suspected: `number_asked` (check_numbers4.nika) asks only open numbers, not literals, and `check_core_flow_try_catch` does not ask its fallback tail. Making `number_asked` recurse into tuples and calling it from the catch did not refuse them, so the literal check lies elsewhere (the path that refuses `let x: u8 = 300`, perhaps `constant_fits` in check_numbers5.nika).
Needs: none
Changelog: A `catch` fallback such as `("x", 0)` over a guarded `(String, i64)` is now accepted; its text becomes owned text, as it already did for a tuple of text only.
Issue: wrong I7: the cause was not in the catch's view check or in async; `text_literal`'s rule that a tuple builds its text only when every part is text (check_texts.nika) refused any call's catch with a mixed tuple.
Owner: none
Comment: none
Friction: the first background cycle was cut off by a timeout and had to be rerun; the batch tuple filter showed settings-disagree failures that passed singly.
Disk freed: 0 (target/nikaia-project-tests 2.0G, / 8.4G free of 252G; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
