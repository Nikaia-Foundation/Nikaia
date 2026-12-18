Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/emit_a_text_literal_as_an_owned_item.nika tests/compiler/tests/emit_a_text_literal_as_an_owned_item.stderr tests/compiler/tests/emit_a_text_literal_as_an_owned_item.stdout
Commit: check: emit of a text literal into a @stream entry of String items builds it as text of its own
Body: check_core_stmt_emit now asks text_literal (ADR-text-representation-v2 D4) for the entry's item type before expect_type, as every other place a String is wanted does, so the literal goes into owned_texts and lowers to an owned String; the entry's item type is cloned out of state.emitting first (holding the match's view across the mutating call drew rustc E0502 in the lowered file). nikaia fmt also re-broke one committed over-long line at check_core_stmt.nika:4017 (format only).
Fixes: #3278
Pushed: local 4afc69df0748343c66c82b26cbaa6ec1db869eaa
Tests: new emit_a_text_literal_as_an_owned_item green under --both-settings, red on $NIKAIA_OLD (d83ae51c5) with NK1102; grammar_emit*, grammar_stream_emit*, an_emitted_call* 11 passed; lower-std fixpoint (lowered.rs unchanged on a second run); cargo fmt, clippy --all-targets -D warnings, pre-push green
Gate: green
Deviation: the test's entry body is `Close* eof` with `rule Close = "c" -> { emit "close" }` and input "c", not the issue's `Close eof` with `rule Close = ""`: that body is now accepted by the checker but refused by the emitter (Found below), so the test pins the literal fix alone
Found: a @stream entry whose items come from `emit` but whose body has no repetition passes the checker and then stops in the emitter without an NK code; `pub grammar G {\n\trule WS = "" -> { }\n\t@stream entry rule items() -> String = Close eof\n\trule Close = "" -> { emit "close" }\n}\nfn main() throws {\n\tfor item in G::items("") {\n\t\tprintln(item)\n\t}\n}` built with target/fast/nikaia at this commit prints `error: The compiler can't translate this `@stream` entry: its body has to hold one repetition of a rule, `item*`, `item+`, `item{2,5}` or `list(item, sep)`.` at 3:2; expected: either it runs and prints `close` (grammar_stream_refused in check_grammar.nika says an emitting entry "needs neither the one alternative nor the repetition", amended 2026-11-18, #2061) or the checker refuses it with NK1349 (Part II 10.x: "exactly one element ... repeats a rule ... any other body is NK1349"); the two disagree, no decision yet which holds; traced: check_grammar.nika grammar_stream_refused returns null for `emitted` before the repetition check, while emit_grammar.nika (the `folds != 1` refusal near line 1260) demands exactly one fold
Needs: none
Changelog: `emit "text"` into a `@stream` entry whose items are `String` is accepted and builds the literal as text of its own, as everywhere a `String` is wanted (ADR-text-representation-v2 D4); before it drew NK1102 asking for a `.clone()` that NK1301 then refused.
Issue: wrong I7: the cause is confirmed (check_core_stmt_emit never asked text_literal), but the issue's probe body `Close eof` is not a shape the emitter can lower, so its Done when ("the probe builds and prints close") cannot hold for that body; the test uses `Close* eof`
Owner: none
Comment: none
Friction: the first cycle's lowered file failed rustc with E0502 (a match's view of state.emitting held across state.text_literal), a borrow the Nikaia checker did not refuse; `state.emitting.clone()` then drew NK1125 (needs `?.clone()`); the run was interrupted once mid-cycle
Disk freed: none (target/nikaia-project-tests 2.0G, disk 6.3G free, no new entry over 100 MB)
Reviewed: a2c8e494da0c5ae1f9f7d9e6ad9c605c4fbf8eb56aff86a4a2363479a268307c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-07: auto-accepted (Result/Deviation as written)
