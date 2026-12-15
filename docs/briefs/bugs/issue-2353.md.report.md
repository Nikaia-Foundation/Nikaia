Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/lowered/check_core_flow.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_catch_of_a_text_view_handing_back_owned_text_owns_it.nika tests/compiler/tests/a_catch_of_a_text_view_handing_back_owned_text_owns_it.stdout
Commit: A `catch` over a view of text whose block hands back owned text makes the value owned (ADR-282 D4)
Body: `bad.text() catch { error.message() }` was NK1103 "hands back a `String` of its own, but the value it guards is a view of a `String`"; the catch check in check_core_flow.nika (traced) set `owned_catches` only for a type variable beside a plain `String`; it now also does so for a `ref String` guarded value beside a plain `String` block value (not when the block leaves), so the emitter copies the view (`Ok(value) => value.to_owned()`); the probe now prints `text: not valid UTF-8: bad (at byte 1)` (Part I 7.1, ADR-282 D4, as an `if` mixing the two)
Fixes: #2353
Pushed: local c4d251dc8441c13c7c7339b145448352db99594a
Tests: new a_catch_of_a_text_view_handing_back_owned_text_owns_it (fs::map, fs::read with `: String`, a valid file) failed on $NIKAIA_OLD with NK1103 three times, green --both-settings; tests/compiler --filter catch 19 ok; the 5 other NK1103 stderr tests ok; it -- catch 39 ok; pre-push green; lower-std of the new binary left the lowered files as the first run wrote them
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` over a view of text whose block hands back text of its own now gives owned text instead of refusing with NK1103 (#2353).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.5G, 8.2G free on /)
Reviewed: a0c7802e5dca2f4680d09cd29cca18464880222b59a529bb335e03f397b6f117
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
