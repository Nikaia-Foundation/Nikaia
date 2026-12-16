Result: done
Gate: green
Pushed: local 30ef06de64333035925e5137a813f8e511d47429
Tests: tests/compiler an_optional_line_kept_across_turns_is_counted (new, --both-settings) passes; its probe (`let mut prev: String? = null; for l in io::lines() { prev = l }; if prev != null { println("some") }; println(prev ?? "none")`, stdin `b\na\n`) drew NK1343 "expected `Held<..>`, found `Option<_>`" on the binary of 45cc324e7 before the fix and prints `some`/`a` after; filters lines 36, held 28, stream 56, seq 12, option 112, coalesce 49 (--both-settings) and `nikaia test --std --filter grammar_` 21 all green; lower-std at its fixpoint; cargo fmt, clippy -D warnings, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A `String?` that keeps a line of a stream across the turns of its loop is an option of the counted line: `null`, `!= null` and `??` work on it (#3998).
Issue: fits I1-I13
Friction: none
Files: crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/an_optional_line_kept_across_turns_is_counted.nika tests/compiler/tests/an_optional_line_kept_across_turns_is_counted.stdin tests/compiler/tests/an_optional_line_kept_across_turns_is_counted.stdout
Commit: A String? that keeps a stream's line across turns is an option of the counted line
Body: A name a loop over a stream counts and declares `String?` is `Option<Held<..>>`: its `let` writes `None` for `null` and `Some(Held::literal(..))` for a literal, and a `??` on it is opened by the emitter (`match prev.as_deref() { .. }`, owned text where the fallback is a value of its own), with no new `Or` impl (ADR-stream-buffers-v1 D2, supervisor decision on #3998).
Part: #3998
Reviewed: 7bb9d4f0d0cccf00ba99bb78bb1216ff8f02172e7d9d22800fa81928ad3e0cd9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
