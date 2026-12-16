Result: done
Gate: green
Pushed: local 4fea020c6b6d02667a989fa209549d524f2cdbb9
Tests: new tests/compiler the_least_line_of_a_kept_walk_is_counted (the issue's probe, stdin `b\na\n`, prints `a`) and the_least_greatest_and_first_line_of_a_kept_walk_are_counted (`find` then `max` then `min` on three kept `io::lines()`, stdin `b\ncat\na\nd\n`, prints `cat`/`d`/`nothing left`) pass with --both-settings; the probe drew NK1343 (`index::or` of the owned walk's `Option<Text>`, no `Or`) on the binary of 45cc324e7 and, after step 1 alone, rustc "match arms have incompatible types, expected Text found Held"; step 1's an_optional_line_kept_across_turns_is_counted (commit 30ef06de) passes; filters lines 36, held 28, stream 56, seq 12, option 112, coalesce 49 (--both-settings) and `nikaia test --std --filter grammar_` 21 green; lower-std at its fixpoint; cargo fmt, clippy -D warnings, pre-push green; also probed by hand: `let m = c.max(); if m == null {..}; let found = m ?? "none"` in a non-`main` function (atomic count) prints the greatest line
Deviation: none
Found: none
Needs: none
Changelog: `min`, `max` and `find` on `io::lines()` kept in a name keep their candidate as one counted view of the stream's pool, as a loop's `prev` is, and hand it back as a `String?` (#3998).
Issue: fits I1-I13
Friction: none
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_keeps.nika crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_keeps.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/the_least_line_of_a_kept_walk_is_counted.nika tests/compiler/tests/the_least_line_of_a_kept_walk_is_counted.stdin tests/compiler/tests/the_least_line_of_a_kept_walk_is_counted.stdout tests/compiler/tests/the_least_greatest_and_first_line_of_a_kept_walk_are_counted.nika tests/compiler/tests/the_least_greatest_and_first_line_of_a_kept_walk_are_counted.stdin tests/compiler/tests/the_least_greatest_and_first_line_of_a_kept_walk_are_counted.stdout
Commit: min, max and find on lines kept in a name keep one counted line
Body: buffers.nika's plan gains `kept_walks` (by the receiver's node, as the checker's method facts are): `c.min()`, `c.max()` and `c.find(f)` with `c` a `let` of a stream's call count one candidate, pool 3, plain in `main`, atomic elsewhere, and a name a `let` binds the answer to is counted with it. emit_kept_walk then opens the pool (`in_pool_plain`/`in_pool`), walks `next_line()` views and holds the candidate as `Option<Held<..>>` (`emit_held_walk`); a `??` on such a walk is a `match` whose literal fallback is `Held::literal` (ADR-stream-buffers-v1 D2, D5; ADR-tether-v1 D15; supervisor decision on #3998).
Fixes: #3998
Reviewed: 2fe0eeb9b6e303d0c60affe177f9b8cba7c2a2176d7c846a53148cde16bef392
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
