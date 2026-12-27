1. **Cost:** reading how arguments, fields and results are emitted, then three compiler builds (5m16s, 2m06s, 1m54s), and a pre-push over 10 minutes because staged compiler sources run all 1200 expectation tests. Undoing `fmt`'s unrelated hunks in two files took a script.
2. **Looked up:** ADR-277 D7, D8 and D11; that `check_core_literal_by_use` is the shared entry for typed positions; that a function's last expression bypasses it; how `kept_fn_copies`/`uncopied` decide a clone.
3. **Checks:** three issue probes, about 60 small programs, 222 function-type tests in both settings, clippy, fixpoint, pre-push. Wasted: several probes with my own syntax slips, and probes of shapes broken without any fitting, which I only separated afterwards.
4. **One change:** have `builder.md` say to run pre-push in the background when compiler sources are staged, and to probe each neighbour once without the defect's ingredient first.
5. **Issue lacked:**
   - `broke I7`: the cause covered only the `throws` half; `sync` code put where the type may pause failed the same way, as did options, tuples, choices and a function's last value.
   - `knowledge: Lowering and lower-std | A typed position is checked through check_core_literal_by_use, but assignments, call arguments and a function's last expression each have their own path.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A function's tail checks run after its scope is popped, so a rule that looks up a local belongs in check_core_stmt's Stmt::Expr, where flow.tail_value matches.`
   - `Fact: Lowering and lower-std | A Rust cast to SendBoxedIn<'_, _> followed by .await? falls back to the type !, and Result<_, _> does not help; only the full result type does.`
   - `Fact: Core | pre-push with compiler .nika files staged runs 1200 expectation tests and passes the 600 s foreground limit (2026-12-25, on the tree of f5d6d445), so start it in the background.`
7. **Same area:**
   - `Fact: Function values | Kept code is typed in check_core_leaves.nika (check_core_a_kept_lambda, check_core_code_fitted), and written in emit_expr.nika and emit_core_args.nika (emit_fitted_kept).`
   - `Fact: Function values | nikaia test --both-settings with one --filter per test whose source writes a function type ran 222 tests, all green (2026-12-25, on the tree of f5d6d445).`
