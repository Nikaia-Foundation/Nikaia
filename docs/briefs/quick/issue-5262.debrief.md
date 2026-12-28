1. **Most time:** six `lower-std` + build cycles of about 3-6 minutes each. Two were avoidable: one for three unproved overflow sites, one for trying the generic-copy helper on a lone lambda and undoing it. Two pre-push `expectations` runs also cost several minutes each.
2. **Looked up:** how a choice of function values is kept (`check_core_code_wanted`, `check_core_code_kept`, `code_choices`), since the code from #5056 had been reshaped by #4910; ADR-lambdas-v2 D5 and Part I 5.3; how `state.expected` and `flow.tail_value` mark a function's result.
3. **Checks:** about 60 probes, `lower-std` fixpoint, clippy, `warnings`, `unproved`, lambda/choice/function tests at both settings, pre-push twice. Wasted: the first clippy/`warnings`/`unproved` round, repeated after the overflow fix, and several probes with syntax slips (`mk(3)(1)`, `f(1)!`).
4. **One change:** have builder.md run `unproved.nika -- --check` right after the first green `lower-std`, for any new arithmetic too, not only for a new index, slice or division.
5. **Issue:**
   - `complete`: the probe, expected output, ADR and suspected function were there, and the suspicion was right.
   - `knowledge: Lowering and lower-std | A choice of function values is kept by calling check_core_code_wanted before the walk and check_core_code_kept after it; code_choices then makes the emitter write the type.`
6. **Traps:**
   - `Fact: Core | A new += or - on an i64 in a compiler .nika counts as an unproved overflow site as an index does; collect into a list and ask len(), or guard first, and run unproved.nika -- --check before the commit cycle.`
   - `Fact: Probes | A call's result cannot be called directly (mk(3)(1) does not parse); bind it with a let first.`
   - `Fact: Lowering and lower-std | In a lambda's body state.expected is null, so a walk ahead from the function must not read a return inside a lambda as the function's own.`
7. **Same area next:**
   - `Fact: Lambdas typed by use | Start at check_core_stmt_lambda_by_use, check_core_stmt_handed_to and check_core_stmt_code_wanted in check_core_stmt.nika; CheckAhead.choice marks a value that needs a whole type.`
   - `Fact: Lambdas typed by use | nikaia test --both-settings --filter lambda --filter choice --filter function in tests/compiler covers it: 389 tests, 2026-12-27, f10c9042.`
   - `Fact: Lambdas typed by use | Unproved sites of crates/nikaia-compiler/src: index 871, overflow 909, division 3 (2026-12-27, f10c9042).`
