1. **Cost:** build cycles, about nine at 5 to 15 minutes each. Three of the later ones went on one struct field (`spans` in `named_steps.nika`): E0502 twice, then NK2302. Earlier ones went on NK refusals and three rustc errors in my own `.nika`.
2. **Looked up:** where a function value is lowered (`emit_core_args.nika`, several branches by arity, lent, boxed and never-fails), that `named_steps.nika` rewrites `map(f)` before the checker runs, and how `meta::here()` gets its place.
3. **Checks:** six new tests, 11 filters in both settings, `options_only::`/`one_name::`, clippy, warnings, pre-push.
   - Wasted: one filter round with `--skip` (refused, and my grep hid it), one `warnings.nika` without paths (counted 0 files), two unit-test filters that matched 0 tests, one pre-push cut off by a 115 s timeout.
4. **Change to builder.md:** drop `--skip` from the `nikaia test` advice, or say which command takes it. The larger saving would be a way to run rustc on one lowered file before the full cycle; I know of none.
5. **Issue lacked:**
   - `broke I7`: the cause was not run in its other forms; constructors, methods by path and `if` arms fail too, while fields, results and lists already worked.
   - `knowledge: Lowering | A function named in map, filter or fold is made a lambda by named_steps.nika before the check, so emit_core_args.nika never sees the name.`
6. **Traps:**
   - Fact: Core | `nikaia test` has no `--skip` (2026-12-24, 0307b727); read the exit code, since a grep for failures hides the usage error.
   - Fact: Core | `scripts/warnings.nika` without paths counts 0 files and says green; hand it the changed `.nika` files.
   - Fact: Core | Run pre-push in the background when compiler `.nika` files are staged; it did not finish in 115 s (2026-12-24, 0307b727).
   - Fact: Lowering | A function that returns a struct holding a view may be lowered as borrowing its other `ref` parameters too (`rsrc_method` in `views.nika`), which shows only as rustc E0502.
7. **Same area next:**
   - Fact: Function values | Key files are `check_decls.nika` (`function_value_key`), `emit_core_args.nika` (`emit_arg_optioned_value`, `emit_arg_named_call`, `emit_arg_into_the_box`), `emit_expr.nika` and `named_steps.nika`.
   - Fact: Function values | Still NK1343 on 0307b727 (2026-12-24): `if` arms, `ref self` methods of small copyable structs, a throwing function bound by `let`, a `String` function handed to `fn(T)`; `tt(P::len)` draws a false NK1102.
