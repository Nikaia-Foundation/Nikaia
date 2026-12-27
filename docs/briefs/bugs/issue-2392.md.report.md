Result: done
Files: crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/runtime/lowered/error.rs crates/nikaia-std/src/runtime/lowered.rs tests/compiler/tests/an_item_a_walk_lends_beside_a_concatenation_is_read_as_text.nika tests/compiler/tests/an_item_a_walk_lends_beside_a_concatenation_is_read_as_text.stdout
Commit: An item a walk lends beside a `+` is read as text
Body: Probe `fn main() throws { let listed: Vec[String] = ["a"]; let words: Vec[String] = "x y".split(" ").collect(); for made in words.iter() { println(listed[0].clone() + made) } }` gave NK1343 `Text: Plus<&&str>` on HEAD 8b94facd3; now prints ax, ay (ADR-081 D2: text + text concatenates). Cause traced: `check_takes.nika` `a_concatenated_name` returned early for every view side, so an item lent by `.iter()` (in `flow.lent_text_params`) over a list whose text tiered to `&'static str` went to `concat::plus` as `&&str`, which no `Plus` impl takes (a plain `for x in xs` copies it out with `*x`). Now such a name goes into `lent_concatenated` and lowers as `AsRef::<str>::as_ref(&*x)`; same for `"b" + made`, `String + made`, `enumerate`, a `map` lambda. Only other lowered change: runtime `error.rs` `indented` (a `lines()` item) now reads `as_ref(&*line)`, same behaviour.
Fixes: #2392
Tests: new tests/compiler/tests/an_item_a_walk_lends_beside_a_concatenation_is_read_as_text fails on $NIKAIA_OLD (NK1343 Text: Plus<&&str>), passes --both-settings on the new binary; the five existing concatenation tests (a_name_beside_a_concatenation_read_again_is_lent, concat_a_borrowed_left_side_keeps_the_right_buffer, every_shape_of_text_plus_text_concatenates, words_of_a_concatenated_text_live_as_long_as_the_list, a_view_of_a_concatenated_local_is_returned_owned) pass --both-settings; lower-std fixpoint stable
Gate: green
Deviation: none
Found: `fn main() throws { let words: Vec[String] = "x y".split(" ").collect(); for m in words.iter() { println(m + "b") } }` (target/fast/nikaia run, built from HEAD 8b94facd3 plus this fix) gives NK1103 "This value is a `Vec[String]` whose items are views, but the `let` declares a `Vec[String]` whose items are their own" at the `split().collect()`, while the same `let` with `"b" + m` (item on the right) is accepted and prints bx, by; it should be the same for both, since only the side of the `+` differs (ADR-081 D2); suspected: `text_tiers.nika` `tier_expr` `Expr::Binary` marks a still left operand `kept_unseen`, which asks owned items of `words`, and the checker then refuses the views from `split`; cause unknown beyond that
Needs: none
Changelog: An item a walk lends (`for x in xs.iter()`, `enumerate`, a `map` lambda) can stand beside a text `+` when the list holds text views; it no longer gave an internal compiler error (NK1343).
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 1.8G, disk 14G free of 252G, no new cache entry over 100 MB
Reviewed: 56d0ac42db58f4affa1f2b8be26f89aa1145f33fdb9a2a21d6e1fa1a52e82419
Pushed: local 8110b77004afd6668f4857e1cd3628ab77313f3a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
