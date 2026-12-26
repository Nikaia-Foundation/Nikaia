Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_name_built_into_a_list_a_keeper_takes_is_moved.nika tests/compiler/tests/a_name_built_into_a_list_a_keeper_takes_is_moved.stderr
Commit: A name built into a let-bound list a std keeper takes is moved into it, so a later read is NK2105 (ADR-views-v4 D5)
Body: text_tiers.nika late walk: `late_literal_parts` records the names a let's literal lends; `late_kept_literals` marks them kept when the bound name is handed to a std parameter that owns its text inside (`std_keeps_text_inside`); `late_arms` drops kept names from the late arms and lent set, so the read after is the move check's NK2105, as for the inline `process::run("echo", ["-c", t])`; a literal that stays in the function still lends (D5).
Fixes: #2631
Tests: new test a_name_built_into_a_list_a_keeper_takes_is_moved (NK2105) failed on the unfixed binary with NK1103 at 17:29 ("items are views, but the let declares ... their own"); tests/compiler filters list 222, literal 84, lend 32, views_ 69, view_ 166 all ok; it `text_tiers:: views_` 85 ok; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: a lent let-list moved into a local `Vec` is dropped after the move: `fn who() -> String { let mut s = String::new(); s.push_str("hi"); s }` / `fn main() throws { let t = who(); let mut all: Vec[Vec[String]] = []; let args = ["-c", t]; all.push(args); println(all.len()); println(t) }` gives NK1343 "use of moved value: `args`" (the lowered code reads `all.push(args); ::core::mem::drop(args);`); it should print 1 and hi (ADR-views-v4 D5: the list stays in the function and lends); without `println(t)` it works; traced: check_core_stmt.nika `check_core_view_lists_end` records a view_list_drop after the last use even when that statement moves the list, and emit_stmt.nika `emit_view_list_drops` writes it
Found: a lent let-list handed to a user fn that keeps it is miscompiled: with the same `who`, `fn hold(mut all: Vec[Vec[String]], v: Vec[String]) { all.push(v) }` / `fn main() throws { let t = who(); let mut all: Vec[Vec[String]] = []; let args = ["-c", t]; hold(all, args); println(all.len()); println(t) }` gives NK1343 "lifetime may not live long enough" (it lowers to `fn hold(all: &mut Vec<Vec<&str>>, v: Vec<&str>)` and `hold(&mut all, args); ::core::mem::drop(args);`); it should either run (1, hi) or draw NK2105 like a std keeper; suspected: the late walk in text_tiers.nika lends into a user parameter that keeps the list, without a shared lifetime on `hold`'s signature; the check that settles it is to lower the probe and look at `hold`'s signature
Needs: none
Changelog: Fixed: a name put into a `let`-bound list that a std function keeps (`process::run("echo", args)`) and then read again is refused with NK2105, as the inline list is, instead of a false NK1103
Issue: wrong I7: since #2916 (c0895015b) the symptom is a false NK1103 at the `let`, not NK1343, and the cause is not the checker's move tracking or `tier_let` but the late walk in text_tiers.nika (`late_lendable`/`late_arms`), which lent a literal's names even when the list goes to a keeper
Friction: none
Disk freed: none (cache 556M, / 12G free, no new entry over 100 MB)
Reviewed: a8bfe943dfe7a2ddc3c86b1d12f5c61cf7b3dfb04f71126c70f5c685155086e8
Pushed: local e1dc131814f0fe316e528f80cfa4734424fccd01
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
