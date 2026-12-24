1. **Cost:** three build cycles of about 10 minutes each. The first stopped on one `NK1125`, the second on a Rust `&str`/`Text` slip, and the third fixed my own crash (`places.get(-1)`). One very large grep and one trace printed in full also cost context.
2. **Looked up:** who calls `check::walked`, found with a backtrace build; that `nikaia check` also lowers the program; how `proofs::in_parallel_deep` hands thread state to workers; that a text is cut with `before`/`after`, not brackets.
3. **Checks:** `lower-std` to its fixpoint, 85 `tests/compiler` programs under both settings, 118 `it` tests, the fails-before run, clippy, two perf rows before and after, pre-push with 1090 expectations. Wasted: the first two cycles' second `lower-std`, and checking the tests with my tracing binary.
4. **One change:** the cycle in `builder.md` should stop at the first `lower-std` refusal and run `cargo check` before the build, instead of running on.
5. **Issue:**
   - `wrong I7`: `check` also lowers, so with a dependency a `ledger` and a `propagation` walk follow the check.
   - `wrong I7`: an `instantiations` walk runs inside another walk of the same worker, so "do not overlap" cannot hold for every program.
   - `knowledge: Core | nikaia check lowers the program after checking it, and the emitter walks a file again where the check's facts are not reusable, as with a dependency.`
6. **Traps:**
   - `Fact: Core | A tracing build made with cargo build stays in target/fast/nikaia until the next good build, so rebuild it right after restoring the source.`
   - `Fact: Core | A list's get(i) with a negative i stops at run time ("a count cannot be negative") instead of giving null.`
   - `Fact: Tests and the gate | NIKAIA_LOWER_THREADS=1 on a nested nikaia check makes the order of its passes the same in every run.`
7. **Next builder:**
   - `Fact: Check walk | CheckWalks in check_steps.nika holds every walk of a command, proofs.rs (with_walks, without_walks) carries it to the workers, and check::walked is the one place a walk begins and ends.`
   - `Fact: Check walk | lower-std --walk (D8) can open the same record with proofs::with_walks; only workers started through proofs::in_parallel inherit it, not those of sysroot::in_parallel.`
   - `Fact: Check walk | nikaia run scripts/perfgate.nika -- --running --only check.gate,check.chain gave check.gate 1106437709 and check.chain 475404613 on 423e39905f's tree (2026-12-24, fast build, callgrind).`
