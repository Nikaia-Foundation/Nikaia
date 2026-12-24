(1) Most turns went into the probe matrix (method against free-function twin, `mut`, `keep`, `String`, pausing, cross-file) and sorting its failures into mine and already there. Hand-undoing `nikaia fmt` churn in three files came next. My context was compacted once, so this ranking rests on a summary.
(2) The brief could have named: `function_as_a_value` (check_decls.nika), `lends_where_a_function_type_reads` (check_arguments.nika), `keeps_by_value` (keeps.nika), and the known-defect pin in `tests/compiler/tests/known/`.
(3) Ran: two build cycles, the new test, nine related filters, fmt, clippy, pre-push. Wasted: unit-test filters on the changed modules (0 tests exist), filter `as_a_value` (no match), and a `beside` run whose output I cut with `head`, so only its one failure was read. The extended test was never rerun on the old binary, only its first version.
(4) In builder.md: "`nikaia fmt` a scratch copy and take only your hunks; HEAD holds unformatted `.nika` files."
(5) What the issue lacked:
- `wrong I7`: the receiver test in `emit_arg_lent_params` was one of three causes; every `Expr::Path` was dropped before it.
- `rules-gap`: it did not name the known-defect test that pins it, which the fix must move.
- `knowledge: Lowering | keeps.nika kept by value the parameters of any method named as a function value; since 54bc610d only those a grammar's fold/par_fold names, or that hold a view.`

(6) Traps:
- `Fact: Core | nikaia test --project tests/compiler rewrites the toolchain line of tests/compiler/nikaia.lock when the local rustc differs; put it back before committing.`
- `Fact: Core | nikaia fmt on check_arguments.nika, check_core_args.nika or check_decls.nika reformats lines you did not touch (2026-12-22, c82b44b6d).`

(7) For the next builder here:
- `Fact: Function values (new) | Key files: emit_core_args.nika (emit_arg_lent_params, emit_arg_called, emit_arg_params), check_decls.nika (function_as_a_value), check_arguments.nika, keeps.nika; test with nikaia test --both-settings --project tests/compiler --filter function_value.`
- `Fact: Function values (new) | a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out is red with 4 NK1343 on c82b44b6d without 54bc610d (2026-12-22).`
