Result: done
Files: crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/table.rs tests/compiler/tests/a_cut_of_a_methods_result_in_a_let_outlives_the_statement.nika tests/compiler/tests/a_cut_of_a_methods_result_in_a_let_outlives_the_statement.stdout
Commit: A cut of a method's result in a let is held before the statement, also where a type rule's claim wraps the call
Body: emit_core_hold_indexed_call (emit_core_reads.nika) held only a free call's result before a let/assignment that indexes it (#1523); a method call was never held, so `let all = self.copied()[0..<1]` lowered to `get(&self.copied(), 0..1)` and failed with E0716 with or without a rule. With a rule, tr_leaving wraps the call as `{ claim; self.copied() }`, a block. New emit_read_made_for_the_statement holds a call, a method call where the chain cuts (a range index, self.slices), and a block whose tail is one of them. Element reads of a method's result stay unheld (Rust extends `&tmp[0]`). The fix is in the emitter, not type_rules: the claim block is bound first, which keeps the claim's order. Holding a view-returning method is safe even when the cut is handed back (index.rs's `&'b T` Get impl ties the answer to the inner reference; pinned by handed_back in the test). The std lowered table.rs changes at three raw-pointer cuts (`end.cast::<u8>()` now bound first, a Copy NonNull: same code).
Fixes: #3664
Tests: new tests/compiler/tests/a_cut_of_a_methods_result_in_a_let_outlives_the_statement (Bag with a rule: mut self, ref self through a view, a cut handed back; Loose without a rule; one in main): on $NIKAIA_OLD NK1343 "temporary value dropped while borrowed" at lines 21, 45, 55, now prints 1 3 2 2 1, --both-settings ok; the issue's probe prints 1; tests/compiler --filter cut 63 ok, held 30 ok, rule 95 ok; clippy -D warnings clean, cargo fmt clean; lower-std fixpoint clean; pre-push green (expectations 967)
Gate: green
Deviation: none
Found: A `let mut` over a cut of a call's result with String elements, then an assignment of another cut, is NK1343 "mismatched types, expected `&&_` found `&_`" (on $NIKAIA_OLD and on HEAD with this fix): `fn word(t: String) -> String { let mut s = String(); s.push_str(t); s }  fn make() -> Vec[String] { let mut out: Vec[String] = []; out.push(word("a")); out.push(word("bc")); out }  fn main() throws { let mut all = make()[0..<2]; all = make()[0..<1]; println(all.len()) }` lowers the let as `let mut all = &nikaia_std::index::get(&__nikaia_held_0, 0..2);` and the assignment without the `&`; it should print 1 (Part I 6.5: a cut is a view, the let and the assignment bind the same type); the same in a ref self method with `self.copied()`; suspected: the checker marks the let in lent_lets (check_core_stmt.nika, check_core_stmt_lent_let via the seen_through/element_view flags near line 1924) though get() of a range already answers a view; check: `nikaia lower` the probe with the let as `let mut all = make()[0..<2]` alone, a Vec[i64] cut lowers without the `&`
Needs: none
Changelog: Fixed: a cut of a method's result kept in a `let` (`let all = self.copied()[0..<1]`) is no longer refused by rustc as a dropped temporary, in a type with a rule too.
Issue: wrong I7: the cause is not only tr_leaving: without a rule the probe failed too (the issue says it prints 1); the emitter held a free call before a cut but never a method call, and the rule's claim block was a second shape of the same miss
Owner: none
Comment: none
Friction: nikaia fmt on emit_core_reads.nika rewrote 258 lines of pre-#2976 shapes (#4100); I put back HEAD's text with only my hunks and re-lowered, one extra lower-std
Disk freed: none (cache 765M, 44G free, no entry over 100 MB)
Reviewed: 36a47d6b6f9072dd91be3d7a6100e5afcc21fe21d118529d3ed58939b4365557
Pushed: local 78a5b6a9cb744344237e9fcb918b626654ea4179
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
