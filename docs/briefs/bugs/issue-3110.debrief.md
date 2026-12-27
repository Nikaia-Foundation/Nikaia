1. **What cost the most.** Whole-package `check --tethers` runs of the compiler package: 642 s on the old binary, then 352 s and 253 s after each fix. I also needed gdb stack samples, 80 worker samples, to find the hot spot, because callgrind on a 10-minute check is not usable.
2. **What I had to look up.**
   - That `check::PackageFacts::of` (#2685) already existed and that only `sysroot` used it.
   - The ledger pass (`contracts::checked_units`), the project check (`Around`, `CheckHost`) and the tethers propagation each re-read the files beside a unit.
   - `Seeds::read_with` calls `emit_seeds_reached` once per unit.
3. **Checks.**
   - Run: the `lower-std` fixpoint, `--filter tether` (8/8), `--filter package` (37/37), the `project::`, `check::` and `contracts::` lib tests, the `it` tests `errors_lowering::` and `send::`, clippy, fmt and pre-push.
   - Wasted: one clippy round, which found the `Around { .. }` initializers in the `it` tests; a grep before building would have found them.
   - I diffed the stdout of the full timing runs, which was needed, but each diff cost a 4- to 10-minute run.
4. **One change that would have saved the most.** Give the issue or brief the sampling recipe for a multi-minute check: gdb `thread apply all bt` samples, not callgrind. Also name the hot callees: `check_core_returned_beside` and `emit_seeds_reached`.
5. **What the issue lacked.**
   - `wrong I7`: the issue's 1470 s was on one core and before #3112. On 5bbe64e01 with 4 cores it was 642 s. The main costs were the per-unit quadratic seeds fixpoint and `check_core_returned_beside` re-reading the beside files, not the proofs-book walk.
   - `rules-gap`: the issue had no limit a test could pin. At 253 s a whole-package check sits next to the 300 s test limit, so no timing test was possible.
   - `knowledge: Core | PackageFacts::of builds a package's facts once and must be passed through Around.package, check_for_the_ledger and propagation, or each unit re-reads every file beside it.`
6. **Traps for the next builder.**
   - `Fact: Core | Adding a field to project::Around breaks the struct literals in crates/nikaia/tests/it/errors_lowering.rs and send.rs, which only cargo clippy --all-targets shows.`
   - `Fact: Core | PackageFacts has no Debug, so a struct holding it cannot derive Debug.`
7. **For the next builder in this area.**
   - `Fact: Check performance | key files are crates/nikaia/src/project.rs (check_ahead, tethers_report), crates/nikaia/src/check/mod.rs (propagation, check_for_the_ledger), contracts/mod.rs (checked_units) and emit_seeds.nika (emit_seeds_reached).`
   - `Fact: Check performance | measure with time target/fast/nikaia check --tethers crates/nikaia-compiler/src/ty.nika on 4 cores and diff its stdout against the previous run.`
   - `Fact: Check performance | 2026-12-15: 642 s on 5bbe64e01, 352 s with the emit_seeds worklist, 253 s with PackageFacts plumbed through (commit 99284b01), stdout identical.`
