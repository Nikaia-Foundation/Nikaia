1. **Most costly:** `nikaia check` type-checked my code clean, but its errors (NK1343, the internal compiler error) only showed up when the package was built. I wrote the Fourier sampler and the export, then found both defects late, in the rod build. On top of that:
   - a 28-minute whole-package run overlapped my own edits and gave 20 failures that told me nothing;
   - a test filter of mine dropped the pass/fail lines, which cost a second 6-minute run.
2. **Looked up:** how to build a cnf from an SMT-LIB source (`sv_class_line`); how `sv_line_stats` dispatches engines; that the #4018 set is `target/pbset`, not fetched; that CDCL(T) restarts happen only when `pb.whole`; that the `nikaia.*` files are committed with the sources; where `proven::slot` and `??` are emitted.
3. **Checks:** `nikaia check`, the filtered package tests, the rod build, the whole package (111/111), pre-push, the commit dry run, and probes of both defects. Wasted: the first whole run, started mid-edit, and the first filtered run, whose filter hid the results. `nikaia check` gave false confidence, since it does not run the rustc stage.
4. **One change:** in builder.md, "after `nikaia check` of a new package file, build the package once (`nikaia test --filter <one test>`) before writing more; `check` does not run rustc, and NK1343 shows only there."
5. **What the issue lacked:**
   - `rules-gap`: no measuring command or set path for item 5 (the PB set at `target/pbset`, rod `run --engine new:stages=...`).
   - `knowledge: Core | CDCL(T) restarts happen only in the whole-query pb mode, so restart-indexed hints apply only to restart 0 elsewhere.`
   - `broke I9`-like: item 5 needs a rod build, which the pinned-compiler lane did not say is allowed.
6. Traps for the next builder:
   - `Fact: Core | nikaia check accepts code that rustc refuses (NK1343); build the package once (nikaia test --filter X) right after adding a file.`
   - `Fact: Lowering | `x ?? return f(f"...")`, where f's result keeps its String parameter, gives NK1343 "cannot return value referencing temporary"; the `if` return form gets a keep and passes.`
   - `Fact: Lowering | in a package with bounds proofs, `grad[atoms[a].bits[i]] += ...` lowers the inner `atoms[a]` as `proven::slot(&mut atoms)`, giving NK1343 when atoms is not mut.`
   - `Fact: Core | a String field whose other writes are only `""` literals is inferred as a view, and assigning an owned String to it draws NK1105.`
7. Solver work area:
   - `Fact: Solver | draft of the Fourier sampler and PUBO/QUBO export on local ref wip/issue-4020 (a50113bb, 2026-12-20); it waits for the two NK1343 fixes.`
   - `Fact: Solver | logic package whole run 111/111 passed in about 28 min at cc9e02a0c (2026-12-20); rod binary target/solver-rod/0db88dc06c47d3a8/solver_rod.`
   - `Fact: Solver | `log=true` prints a `hints:` line, and `hints=LOG` replays the search without sampling (sv-params-10, cc9e02a0c).`
