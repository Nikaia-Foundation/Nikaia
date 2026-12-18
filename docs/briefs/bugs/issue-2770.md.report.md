Result: done
Files: crates/nikaia-std/src/compiler/check_defaults.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_fold.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_defaults.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_fold.rs tests/compiler/tests/a_grammar_fold_of_text_owns_its_accumulator.nika tests/compiler/tests/a_grammar_fold_of_text_owns_its_accumulator.stdout
Commit: A grammar fold whose accumulator is text owns it, as Iter::fold's does
Body: Cause traced: `check_defaults_fold` (check_defaults.nika) typed the accumulator as the init's type, a text view (`ref String`) for a literal or an input binding, and `emit_fold` (emit_fold.nika) handed the init over as is (`|| "q"`), so the fold built `&str` and the rule's `{ r }` met `Text` (NK1343), and a step `a + b` was NK1102. Now a text-view accumulator is typed `String` (`unviewed_type`), recorded in the new fact `fold_text_inits`, and the lowering writes `|| nikaia_std::block::Text::from(init)` (a maker `fn { "m" }` as `Text::from((maker)())`, a binding without `.clone()`), as `Iter::fold` already writes `String::from("q")`. Probe `entry rule top -> String = h:W r:fold(N, "q", fn(a, _b) { a }) -> { r }` on "aaxx" now prints `q` (Part II 10.7); init `h` prints `aa`; step `a + b` prints `qxx`.
Fixes: #2770
Pushed: local 05c50bf071a14c0028c77f16af15640a1d59030d
Tests: new tests/compiler/tests/a_grammar_fold_of_text_owns_its_accumulator ok --both-settings, and it failed on $NIKAIA_OLD (58aed88e7) with NK1102 twice; the Found's p1/p2 were NK1343 there. grammar_fold_init_binding, par_fold_limit_option, par_fold_workers_refused_in_a_grammar ok; lower-std fixpoint stable (lowered.rs md5 equal after a second build); clippy nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A grammar `fold` with a text accumulator (`fold(N, "q", fn(a, b) { a + b })`) now builds and hands back an owned `String`, as `Iter::fold` does; before it was NK1343 or NK1102.
Issue: complete
Owner: none
Comment: none
Friction: the first cycle was killed when the session ended (exit 144) and had to run again; a struct literal in an `if` condition (`if acc == Ty::Named { ... } {`) is a parse error, so I wrote it as a `match`
Disk freed: none; target/nikaia-project-tests absent, 13G free on /, no new cache entry over 100 MB
Reviewed: 91d75274d7b180a70cb14ffc0e8cddda7dd9befe666fad1798e2bd86c7b4dbad
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
