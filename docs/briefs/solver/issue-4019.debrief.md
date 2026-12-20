1. **What cost the most:** the first kernel approach. I built the substitution on the Hermite form from #4017 (`sv_hnf`), and it overflows `i64` on just two market rows of ten columns. I then switched to LLL on the embedded basis. After that, every `nikaia test --filter` run in `packages/logic` cost about 4 minutes of compile, and the whole package about 10. My first measurement also showed the stage doing nothing: the order encoding (`enc:`) hands the 0/1 columns to the SAT core, which decides them before any split on the new directions.
2. **What I looked up:** what `enc:` and `pb` do in `sv_strategy_pick`, and that the pick sets the encoding on these files. That `proved` in the rod's output already means `sv_check` accepted the log (`sv_rod_line.nika`). That `solver.nika run --engine` takes no `new:name=value`, while the rod binary does. That `SvParams.version` must change whenever a default does.
3. **Checks:** the market tests (filtered), the logic package twice (once wasted: the first run came before the encoding change), one filtered parameter test, market on and off (with and without the encoding), QF_LIA on and off (581 files, three in parallel), and pre-push. Wasted: the first package run, and the time spent on the `i64` Hermite form.
4. **One change that would have saved the most:** the brief should say that the pick turns on `encode` for 0/1 rows, which hides any split-order stage. The probe should be run with `new:encode=false` first.
5. **What the issue lacked:**
   - `wrong I7`: the issue builds the reparametrisation on #4017's Hermite form, which overflows `i64` on market split. LLL on the embedding (eᵢ, N·Aᵢ) gives the kernel directly.
   - `knowledge: Core | The order encoding (#4018) masks any simplex branching heuristic on 0/1 problems; measure with new:encode=false too.`
   - `rules-gap`: no rule asks an issue to name the existing stages its new stage interacts with.
6. Fact: Core | In this shell `join` runs the Rust binary of `benches/overlap` (a profile alias) and panics on text; use `paste` or `awk` instead.
   Fact: Core | `solver.nika run --engine` accepts only fm, new, new-fm and new-simplex; for an on/off comparison call the rod binary `target/solver-rod/<key>/solver_rod new:name=value FILE` directly.
7. Fact: Solver | The lattice stage is `packages/logic/src/sv_lattice.nika`; the pick sets it in `sv_strategy_pick` (`lattice`, `lattice_coefficient`), and `sv_smt.nika` skips the encoding where it finds directions.
   Fact: Solver | Market split at 10 s (2026-12-19, 888261fb): ours proves 12/12 with the stage (4x30 in 3.3 to 9.1 s), 8/12 without it; z3 5.5.0 and cvc5 1.2.1 prove 8/12 each.
   Fact: Solver | QF_LIA 581 files at 10 s, three jobs in parallel (2026-12-19, 888261fb): the same answer with and without the stage, 525 solved, and the stage fires on no file. 525 is lower than the 571 of #4155's run because that run used another setup.
   Fact: Solver | The "no stage" column comes from the earlier `compare` run on d9329e50 and the "stage" column from a shell timer, so the two are not timed the same way.

The report file changed on disk after my commit; I have not read the new version.
