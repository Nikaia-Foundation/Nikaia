Result: done
Gate: green
Tests: new tests/compiler/tests/a_kept_filter_over_a_list_of_text_outlives_its_steps.nika (.stdout `2` `1`, the issue's probe), --both-settings ok; on the binary with only the fix for #3999 (c3022516e) the probe drew NK1343 "`xs` does not live long enough" at the `push`, now `2` `1`; --filter lambda 93 ok, lazy 3 ok, filter 11 ok, chain 40 ok, text 354 ok, kept 159 ok, step 60 ok, view 415 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A list of text whose steps are kept in another list (`ss.push(xs.iter().filter(..))`) is no longer bound again after that list, so it outlives the steps over it and the program compiles and runs
Issue: fits I1-I13; cause traced (it was unknown): the lowering wrote `#[allow(clippy::redundant_locals)] let xs = xs;` after `let mut ss = []` (view_list_rebinds, #490), because `ss` is read together with `xs` and its type `Vec[Seq[String]]` names text, so `xs` was dropped before the steps over it in `ss`; the `q` half of the probe's error was #3999's
Friction: none
Body: check_core_view_list_rebound (check_core_stmt.nika) binds a list of views again after a later `let` of what it may view; it now stops before a `let` whose binding keeps a walk of the list (check_core_holds_a_walk_of: its type holds a Seq, check_core_ty_holds_a_seq, and a statement after the `let`, up to the list's last use, hands it an argument that reads the list), as it already stops before a `let` that reads the list. Rebinds after earlier `let`s stay. No compiler or std lowered file changed by it. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_kept_filter_over_a_list_of_text_outlives_its_steps.nika tests/compiler/tests/a_kept_filter_over_a_list_of_text_outlives_its_steps.stdout
Commit: A list of text kept steps walk is not bound again after the list that keeps them
Fixes: #4000
Reviewed: 3924d52ac5e8e59abcaab33c3a0189baf2f8cd6c71f70e8de6ebb7f5ca08f16f
Pushed: local 41757188341fb9ea05efe6e408fe2a541a0d2439
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
