1. **Cost:** five `lower-std`/build cycles. One was wasted because I started it before reading the old binary's two refusals. About two more went on keeping choices for run-only parameters, which I built and then dropped. Reading the long checker files also took many turns.
2. **Looked up:** where a lambda is marked as kept, every place that calls it, how `lambda_expected` reaches a lambda, and ADR-lambdas-v2 D5.
3. **Checks:** about 30 probes, `test --known`, nine `tests/compiler` filters at both settings, `it` (212 passed), clippy and pre-push. Wasted: one full probe round on a binary without my change. The filter runs also hit my new refusal test before its `.stderr` existed. Instruction count was not measured, though `check_core_expr` gained a check per expression.
4. **One change:** make the cycle command in `builder.md` stop when the first `lower-std` refuses. As written, it builds anyway and hands back a binary without the change.
5. **Issue:**
   - `wrong I7`: it suspected the emitter, but the mark was missing in the checker (`check_core_a_kept_lambda`).
   - `broke I7`: the neighbouring forms were not run (last value, `match`, `let`, field, list, argument), and they failed too.
   - `knowledge: Lowering and lower-std | The emitter writes `Kept` only for lambdas in `facts.kept_lambdas`, which `check_core_a_kept_lambda` (check_core_leaves.nika) and `check_core_args_lambda` (check_core_args.nika) fill.`
6. **Traps:**
   - `Fact: Lowering and lower-std | If the first `lower-std` refuses, the build still succeeds without your change, so read its output before running any probe.`
   - `Fact: Core | `nikaia test --bless` writes no `.stderr` for a new refusal test until an empty `NAME.stderr` exists.`
   - `Fact: Core | `nikaia test --known` moves every known defect that passes, also other issues' ones, so check `git status tests` afterwards.`
7. **Next builder (lambdas and kept code):**
   - `Fact: Lambdas and kept code | A new place that keeps code calls `check_core_kept_choice` before walking its value; `check_core_expr` then keeps each arm while its block's names are in scope.`
   - `Fact: Lambdas and kept code | A parameter that only runs its code is lowered as one closure type (`impl AsyncFnMut`), and keeping the arms there refuses correct programs (NK2101) and fails for lent text, so they must be lent (run of #5056, 2026-12-25).`
