Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/check_texts.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_flow.rs crates/nikaia-std/src/compiler/lowered/check_texts.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_catch_of_a_tuple_of_text_and_a_number_builds_its_text.nika tests/compiler/tests/a_catch_of_a_tuple_of_text_and_a_number_builds_its_text.stdout
Commit: check: a catch fallback of a tuple of text and a number builds its text as its own
Body: `async { (async load("long"), async count("a")) } catch { ("x", 0) }` over a guarded `(String, i64)` was NK1103 ("parts are views"), as was `pair(n) catch { ("z", 7) }` over any call: `text_literal` builds a tuple literal's text only when every part is text. The new `tuple_text_parts` (check_texts.nika) builds each text literal part where a plain `String` is wanted and keeps the found type of the other parts; `check_core_flow_try_catch` uses it for the handler's tail. Mismatched parts (`("z", true)`) are still refused NK1103.
Fixes: #3281
Changelog: A `catch` fallback such as `("x", 0)` over a guarded `(String, i64)` is accepted; its text becomes owned text, as it already did for a tuple of text only.
Reviewed: b1e271ea0ac4b989c498ce936a79683adcb9f48b12c26ca0794d062d75132c5d
Pushed: local 1fd10dd1a75e7e84c070446aad56c9b7049659e0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
