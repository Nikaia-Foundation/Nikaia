Result: done
Tests: `a_value_that_holds_a_list_of_views_ends_at_its_last_use` passes in both settings and was moved into `tests/` by `nikaia test --known`; the before binary gives 18 errors on it. `tests/compiler` with the filters view, list, ends, split, struct_, map_, tuple, lambda, drop, cleanup and text: 0 failed (default setting only). `unproved --check` current; second `lower-std` stable; clippy clean.
Gate: green
Deviation: the known-defect program was changed after its first commit (cases added, `given_back` rewritten because the draft was refused by ADR-views-v5 D12 and then changed a text still viewed); no report file was written to `docs/briefs/lowering/`, since the builder rules ask for the report as the final message.
Found: a view pushed out of a list of views into another list keeps the text borrowed: `let mut src = String()`, `src.push_str("x-y")`, `let row = src.split("-").collect()`, `let mut out = []`, `out.push(row[0])`, `println(out.len())`, `src.push_str("!")`, `println(src)` gives `error[NK1343]`, `Rustc output: cannot borrow `src` as mutable because it is also borrowed as immutable`; cause unknown
Found: a list of views whose name is bound twice in its block is not ended: with the same `src` and `row`, `let t = row`, `println(t.len())`, `let t = 5`, `println(t)`, `src.push_str("!")`, `println(src)` gives `error[NK1343]`, `Rustc output: cannot borrow `src` as mutable because it is also borrowed as immutable`; suspected `check_core_view_list_bound_once` (check_core_stmt.nika), which leaves such a name alone
Found: a lazy chain over a list literal bound by `let` is refused by rustc: `let n = 2`, `let it = ["a", "b"].iter().filter(fn(x) { n == 2 })`, `for x in it { println(x) }` gives `error[NK1343]`, `rustc output: temporary value dropped while borrowed`; with the list bound to a name first it runs; cause unknown
Needs: none
Changelog: A text can be changed again after the last use of a struct, tuple, enum, map or list that holds views of it, where the build stopped with NK1343 before.
Issue: complete
Owner: none
Comment: none
Friction: three rebuild rounds of two builds each; clippy ran only after the second `lower-std`, so the drops of mere references showed a round late, and the draft test's invalid cases were found one at a time.
Pushed: local 9725f5277bb054ee3cf36a7845e83701ee1256d8
Commit: A value that holds a list of views ends at its last use
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_view_ends.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_callers.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_height.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_attributes.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_boundary.rs crates/nikaia-compiler/src/lowered/check_buildtime.rs crates/nikaia-compiler/src/lowered/check_calls.rs crates/nikaia-compiler/src/lowered/check_collect.rs crates/nikaia-compiler/src/lowered/check_collect_reread.rs crates/nikaia-compiler/src/lowered/check_compare.rs crates/nikaia-compiler/src/lowered/check_consts.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_crossings.rs crates/nikaia-compiler/src/lowered/check_defaults.rs crates/nikaia-compiler/src/lowered/check_exprs.rs crates/nikaia-compiler/src/lowered/check_fields.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/check_items.rs crates/nikaia-compiler/src/lowered/check_keep_marks.rs crates/nikaia-compiler/src/lowered/check_lambdas.rs crates/nikaia-compiler/src/lowered/check_named_walk.rs crates/nikaia-compiler/src/lowered/check_numbers2.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered/check_patterns.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/lowered/check_refusals.rs crates/nikaia-compiler/src/lowered/check_result_from.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/check_types.rs crates/nikaia-compiler/src/lowered/check_view_ends.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered/comptime_driver.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia-compiler/src/lowered/crossing.rs crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_function_body.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/emit_tail_calls.rs crates/nikaia-compiler/src/lowered/fmt.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/lowered/grammar_run.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/landed.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/ledger_defaults.rs crates/nikaia-compiler/src/lowered/ledger_text.rs crates/nikaia-compiler/src/lowered/libraries.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_array.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_cnf.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_theory.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/order.rs crates/nikaia-compiler/src/lowered/package_plan.rs crates/nikaia-compiler/src/lowered/parser_compare.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered/project_features.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/lowered/prove_kept.rs crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered/prover_calls.rs crates/nikaia-compiler/src/lowered/prover_state.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/rebuild_trees.rs crates/nikaia-compiler/src/lowered/rebuilds.rs crates/nikaia-compiler/src/lowered/render.rs crates/nikaia-compiler/src/lowered/sharing.rs crates/nikaia-compiler/src/lowered/sync.rs crates/nikaia-compiler/src/lowered/sysroot_cache.rs crates/nikaia-compiler/src/lowered/tail_calls.rs crates/nikaia-compiler/src/lowered/tether.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/threads.rs crates/nikaia-compiler/src/lowered/throws.rs crates/nikaia-compiler/src/lowered/traits.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/lowered/type_rules.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered/wait_order.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/bounds_run.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/lowered/panics.rs tests/compiler/tests/a_value_that_holds_a_list_of_views_ends_at_its_last_use.nika tests/compiler/tests/a_value_that_holds_a_list_of_views_ends_at_its_last_use.stdout
Fixes: #5717

> A value that holds a list of views now ends at its last use, so the text those views point into can change afterwards. The work is committed locally as `9725f5277` with `Fixes #5717`, and not pushed.
> 
> ## What works now
> All of the issue's shapes compile and print what they should: the struct through a call, the tuple, the list in a list, and `o = row`. So do enums, maps, fields, nested structs, loops, early returns, moves on one path only, and values read inside a lambda.
> 
> I started from the earlier run's set-aside patch and changed three things:
> - **Lambdas:** a holder read inside a `filter` or `map` lambda is now ended too. The patch treated the lambda as storing the value.
> - **Lookups:** names that are only references, like `m.get(k) ?? return`, are no longer dropped. Those drops did nothing, and clippy refused them.
> - **Test:** its case for a list given a value again after a move was not a valid program, so I rewrote it.
> 
> ## How I checked it
> - The known-defect test passes in both settings and has moved into `tests/`. The compiler from before the change refuses it with 18 errors.
> - The related compiler tests (views, lists, structs, maps, tuples, lambdas, text, drop) all pass, as do the 1373 expectation tests.
> - Clippy, the pre-push checks and the unproved-places check are green, and a second `lower-std` changes nothing.
> 
> The issue's suspected cause was right: only a `let` of a list of views was ever ended. About 125 lowered compiler files changed as well, nearly all of them only gaining the new drops.
> 
> ## Left alone on purpose
> A value with an `impl Drop` or `impl Cleanup` in it still ends at the end of its scope, because the program can see when that happens.
> 
> ## Still broken
> All three end in NK1343, and each also fails without a holder, so they are separate defects. The first two start with this, and end with `src.push_str("!")`:
> 
> ```
> let mut src = String()
> src.push_str("x-y")
> let row = src.split("-").collect()
> ```
> 
> 1. **A view pushed into another list** (rustc: cannot borrow `src` as mutable):
>    ```
>    let mut out = []
>    out.push(row[0])
>    println(out.len())
>    ```
> 2. **A name bound twice in one block** (same rustc error). The check deliberately skips such names:
>    ```
>    let t = row
>    println(t.len())
>    let t = 5
>    println(t)
>    ```
> 3. **A lazy chain over a list literal, bound by `let`** (rustc: temporary value dropped while borrowed). Naming the list first works. I did not look for the cause:
>    ```
>    let n = 2
>    let it = ["a", "b"].iter().filter(fn(x) { n == 2 })
>    for x in it { println(x) }
>    ```
