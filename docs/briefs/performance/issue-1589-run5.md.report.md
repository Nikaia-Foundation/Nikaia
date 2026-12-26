Result: partial; left of #1589: D2 push of a changed cut into an owned slot, the buffer shrink, D5, the Measure figures
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/check_numbers4.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/index.rs crates/nikaia-std/src/search.rs tests/compiler/tests/text_replace_last_use.nika tests/compiler/tests/text_replace_last_use.stdout
Commit: A replace at the last use of a let's text works in that text's buffer (ADR-text-reuse-1 D4)
Body: Checker: a_replace_seen and replaces_at_last_use_said (check_takes) hold a replace on a let's owned text (clone_owners) and fill the new fact replaced_last_uses where no read follows on any path. This is the NK1350 last-use test with its loop/lambda/lent/view guards. The text must also be lone: lone_texts_of (check_function) admits only names read plainly, so no view of them is ever taken, and no argument of the call may read the name. Emitter: that fact emits search::replaced/replacedn(x, ..). A chain ending in replacen no longer takes search::replacen(&..) and copies. Rust changed: GivenText::given_whole (new; impls for Text, String, &T) in index.rs; search::replaced and replacedn are now generic over GivenText. It already fires in std (check_numbers4.rs).
Part: #1589
Tests: text_replace_last_use (new) and text_replace_in_place, filter text_ --both-settings 140 passed. Lowered: dead/chain-end/counted cases use replaced(n)(x,..); read-after, loop, view and self-argument cases still copy. The new program prints the same on $S/old/nikaia: a buffer reuse, not an output fix. lower-std fixpoint reached; cargo fmt, clippy -D warnings and nikaia-std lib tests clean.
Gate: green
Deviation: none
Found: `fn f(s: String) throws { let x = s.clone() + " aacc "; let v = x.trim(); let y = x; println(v); println(y) }` passes check and then fails in rustc with NK1343 "cannot move out of `x` because it is borrowed"; it should either be refused by the checker (a move while a view of it is still read) or lowered with a copy. Cause unknown, suspected in the take/move checks of check_takes.nika (whether a move of a let looks at view_of/clone_loans of views read later).
Needs: none
Changelog: Faster text replace: a replace at the last use of a let's own text, or at the end of a replace chain ending in replacen, now works in that text's buffer instead of copying it (ADR-text-reuse-1 D4).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (project-tests cache 1.9G, disk 8.4G free of 252G; no new cache entry over 100 MB; no own clone target)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: a3175104f369ad950fb3dadf91cbe6537c35d5b59a03477b5c47606dda138c1a
Pushed: local 4784151028f146db35ac78fff618293cbac477b8
Supervisor: 2026-11-19: accepted; the rest (D2 push of a changed cut into an owned slot, the buffer shrink, D5, the Measure figures) stays in #1589 and goes to run6
