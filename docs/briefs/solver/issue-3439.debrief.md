1. **What cost the most.** Identifying the rod binary. `ls -t target/solver-rod/` picked a traced build, because a rebuild that reuses an existing key directory leaves its mtime untouched. I timed the wrong binary and had to redo every comparison. After that, the logic package build (about 3.5 min per `nikaia test --filter`) and two `lower-std` cycles: my test first broke a length invariant, which moved proofs in unrelated functions of the lowered file.
2. **What I looked up.** That `solver.nika`'s `process::run` swallows the solver's stderr, so traces need the `solver_rod` binary run directly. That `packages/logic` is lowered into std (`lowered/logic/`), so a change there needs the `lower-std` cycle and the ledger files committed. Where `big_budget` lives and that no ADR covers it.
3. **Checks.** Useful: the issue's probe; the HEAD-vs-fix rod comparison; the fails-before run; the whole package once; the `lower-std` fixpoint; clippy on nikaia-std; pre-push. Wasted: the first round of "fixed" timings (wrong binary); one `nikaia test` run that died because the cycle deleted `target/fast/nikaia` mid-run (`$NIKAIA_OLD` would have avoided it).
4. **One change.** Have `scripts/solver.nika` print the rod binary's path (or offer `--print-bin`), and say in builder facts to run that binary directly for traces and A/B timings.
5. **What the issue lacked.**
   - `knowledge: Core | packages/logic is lowered into std, so a logic change needs lower-std and commits lowered/logic/* plus the package's nikaia.contracts/derived/proofs.`
   - `rules-gap: the issue did not say whether a faster but still-unknown result counts as done; Done when assumes a single expected output.`
6. **Traps the next builder will meet.**
   - Fact: Core | `solver.nika run` hides the solver's stderr; to trace, run `target/solver-rod/<key>/solver_rod new:cases=N FILE` directly.
   - Fact: Core | A rebuilt rod that reuses an existing `target/solver-rod/<key>` keeps the old mtime, so pick the binary by key or by a `grep -a` for a marker string, never by `ls -t`.
   - Fact: Lowering and lower-std | A package test that pushes into some of a struct's parallel vectors but not the others breaks the prover's length invariants and changes proofs elsewhere in the lowered file; make objects through the type's own constructor functions (`new_var`).
7. **First things for the next builder in this area.**
   - Fact: Solver | `SvSimplex.big_entering`, `big_feasible`, `big_budget` in `packages/logic/src/sv_simplex.nika`; `big_work` is a total for the whole query and is never reset.
   - Fact: Solver | 2026-12-07, 3c7ca917: Fig1 4-piece gives `unknown (cases) 16384` in 2.4 s at cases=16384, `unknown (overflow) 36759` at 131072, and `proved 340960` in 89.8 s with big_budget=5e10 (HEAD d7431a481: 198.5 s).
