Result: done
Pushed: local 9db5441a5da21f14b410ab04611702d1e9e92cb2
Gate: green
Tests: new a_boxed_field_of_its_own_value_handed_over_leaves_its_box and a_let_mut_view_of_a_boxed_field_reads_it_through_the_box pass --both-settings; --filter boxed 21/21, coalesce 42/42, safe_field 4/4, recursive 8/8 (many_lists_grown_together failed once "settings disagree" in the batch, passes alone); the issue's probe and the return/literal/kept-argument/kept-parameter/`?.` shapes failed NK1343 on the unfixed binary of this run and print c now; the let-mut-view shape drew NK1343 "temporary value dropped while borrowed" unfixed
Deviation: both defects (handed-over boxed field; let mut view through ?? opened the box) in one commit, since lowered.rs's LOWERED_DIGEST and nikaia.proofs cover both and a split needs another lower-std round
Found: `struct Code { pub result: Type? }` `struct Type { pub name: String }` `struct Outer { pub code: Code? }` `fn inner() -> Type? { let mut t = Outer { code: Code { result: Type { name: "c" } } }; let mut code = t.code ?? return null; return code.result }` `fn main() throws { println(inner()?.name ?? "none") }` draws NK1343 (rustc: cannot move out of `code.result` which is behind a mutable reference) on HEAD's build, no box involved; should print c (a part handed over out of a `let mut` view is taken out with a stand-in, ADR-views-v5 D18/D20); suspected: check_takes.nika `a_changing_view` is false for a `let mut x = place ?? jump` view (view_of empty, lent_here false), so `a_part_taken_out` gives no stand-in; check: trace `a_part_taken_out` for `code.result`; the boxed twin then also needs `check_core_ops_a_boxed_move` to skip such a view
Needs: none
Changelog: A boxed field of a value of its own leaves its box wherever it is handed over | `return x.f`, `T { f: x.f }`, a call that keeps `x.f` and `opt?.f` over a value of its own now take a boxed field out of its box (ADR-327 D16), as `??` did; a `let mut` view through `??` of a boxed field reads it through the box instead of opening it into a temporary.
Issue: good, probe and suspected cause held (boxed_moves was filled by `??` only)
Friction: none
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_boxed_field_of_its_own_value_handed_over_leaves_its_box.nika tests/compiler/tests/a_boxed_field_of_its_own_value_handed_over_leaves_its_box.stdout tests/compiler/tests/a_let_mut_view_of_a_boxed_field_reads_it_through_the_box.nika tests/compiler/tests/a_let_mut_view_of_a_boxed_field_reads_it_through_the_box.stdout
Commit: A boxed field of a value of its own leaves its box wherever it is handed over, not only by ??
Fixes: #3855
Reviewed: d9d49a5832a3e5df1e4c2c0fc7ebb186c044fdd9c94252d5e0ad8c089990d978
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
