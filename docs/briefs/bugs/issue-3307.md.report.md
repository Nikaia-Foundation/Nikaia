Result: done
Files: crates/nikaia-std/src/compiler/emit_walk.nika crates/nikaia-std/src/compiler/lowered/emit_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_list_of_views_filled_down_a_recursive_walk_takes_no_keep.nika tests/compiler/tests/a_list_of_views_filled_down_a_recursive_walk_takes_no_keep.stdout
Commit: Emit walk: visited_in_* fill one list handed down, and the lowering gives the _into walks no keep (pinned)
Body: The Found's probe passes on develop (HEAD "views: any field of a borrowed element ... (ADR-views-v4 D5)"): emit_walk.nika's visited_in_expr/block/stmt/maybe/all rewritten as `_into` forms taking `mut out: Vec[ref Expr]` (old names kept as wrappers) lower as `fn visited_in_expr_into<'a>(expr: &'a Expr, out: &mut Vec<&'a Expr>)`, no `__keep`, and nikaia-std builds; check_visit_stmt_into (the Found's other half) has lowered so since "The check walk reuses one node list per block, and a lent list of views is lent for the call alone (#3324)", which added that exact shape and changed emit_function.nika's emit_stores_its_elements; most likely the fixing commit (not bisected: no binary from before that commit is kept and a second target/ is not allowed). Pinned twice: the rewritten emit_walk.nika (every lower-std and build lowers and compiles it, same preorder as before, so the emitter's output is unchanged) and the test program a_list_of_views_filled_down_a_recursive_walk_takes_no_keep (match binding, loop element field, nullable, helper over a list), which passed on $NIKAIA_OLD as the Found said the user-program shape did.
Fixes: #3307
Tests: cargo check -p nikaia-std --features compiler on lower_mine's emit_walk.rs clean; new test green (fails-before not shown: the user-program shape passed before too, the Found says so); cycle: old-binary lower-std, build, new-binary lower-std all clean and fixpoint holds (second build compiles nothing); clippy --all-targets clean; lent_list_of_views tests green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Compiler: the emitter's expression walk fills one list handed down instead of joining a new list per node (#3307)
Issue: complete
Friction: none
Disk freed: target/lower-mine 121M removed; target/nikaia-project-tests 1.2G, / 5.4G free, no new cache entry over 100 MB
Reviewed: 7fcc40badfe90e19f23867f786f13e810e59c6483fc3e20dba7fd125d4a87d2e
Pushed: local 699f67045322a478f0caa1374cf8533f5bf32b16
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
