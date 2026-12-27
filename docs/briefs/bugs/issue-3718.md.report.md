Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_struct_or_tuple_result_views_a_parameter_through_a_let.nika tests/compiler/tests/known/a_struct_or_tuple_result_views_a_parameter_through_a_let.stdout tests/compiler/tests/a_struct_or_tuple_result_views_a_parameter_through_a_let.nika tests/compiler/tests/a_struct_or_tuple_result_views_a_parameter_through_a_let.stdout
Commit: A struct or tuple result viewing a parameter through a let is a view (D8, D16)
Body: text_tiers.nika tier_hand_back: hb_root follows a single-name, untyped, non-mut let over a place of a lent parameter (hb_root_within, hb_let_value); a plain tuple result marks each part that, on every way out, is a place inside a lent parameter (directly or through such a let) as a view, with from written or inferred (hb_tuple_views); a parameter handed back whole in a tuple stays a move (ledger.nika a_bound/a_param). Test moved from tests/known/ by nikaia test --known.
Fixes: #3718
Reviewed: 88c70ca0e5eabd93a32f994e054d8ccaf9abc05f9348f2a10dc8da42570e0ec4
Pushed: local f29f4750422d10cf26ead2197b1ffdf194c1bd02
Tests: known test a_struct_or_tuple_result_views_a_parameter_through_a_let failed on HEAD 5b2701b40 (4x NK1104), passes now and moved to tests/ (b9039955 added it); nikaia test --both-settings --filter tuple 111/111, hands_back 34/34, through_a_let 3/3; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: `fn first(xs: Vec[Shelved]) -> Shelved sync { let entry: Shelved = xs[0]; return entry }` (struct Shelved { n: i64, s: String }; main: `let mut a = String(); a.push_str("abc"); let xs = [Shelved { n: 1, s: a }]; let e = first(xs); println(f"{e.n} {e.s} {xs[0].s}")`), nikaia run on HEAD f29f4750 gives NK1343 internal compiler error "Rustc output: mismatched types" at the typed let (lowered `let entry: Shelved = unsafe { nikaia_std::proven::read(&xs, 0) }`); it should be refused as `return (2, xs[0])` is (NK1131 an element of `xs`, which keeps it) or run; cause unknown
Found: `fn firsts(xs: Vec[String]) -> String { let e = xs[0]; return e }` with main `let mut a = String(); a.push_str("a"); let xs = [a]; println(f"{firsts(xs)} {xs.len()}")`, nikaia run on HEAD f29f4750 gives NK1104 "returning a view of a `String`, but ... a `String` of its own"; `return xs[0]` in its place prints `a 1`, and so should the let (ADR-views-v5 D5, D12); suspected text walk of text_tiers.nika (walk_function / lendable_parameter does not follow a let over a lent element), unchecked
Needs: none
Changelog: Views: a struct result handed back through a `let` over a place of a lent parameter, and a tuple result's part built from one, are views of it, `from` written or inferred (ADR-views-v5 D8, D16; #3718)
Issue: wrong I7: the cause is text_tiers.nika tier_hand_back (hb_root did not follow a let local; hb_fn returned early for a tuple result), not check_arm_leaves.nika expect_kept_asked, which only reports the refusal
Friction: HEAD's binary target/bins/5b2701b4026b/nikaia `fmt` reflows ~470 lines of text_tiers.nika and views.nika it did not change (multi-line conditions), so formatting a changed .nika in place sweeps others' code; I restored from HEAD and reapplied my hunks
Disk freed: 0; target/nikaia-project-tests 925M, / 42G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
