1. **Most time:** whole-package `nikaia test` runs in `packages/logic` (about 3.5 min with a filter, longer for the whole package). On top of that, two runs on a HEAD copy to show the four `a_bv_*` failures were already red.
2. **Looked up:** how section 7.1 was measured (rod path, `--stats xor:budget=30000`, `io-method = "blocking"`). I also had to find:
   - where the three files live (`target/satcomp/<family>/`);
   - where a package's lowered Rust goes (`target/nikaia/variants/tests/gen/logic/logic.rs`);
   - that a struct of two `u32` derives `Copy`.
3. **Checks:** filtered and whole-package tests, pre-push (its `derived` step went red until I ran `nikaia build`), `nikaia lower` probes, three parallel callgrind runs. Wasted: the first `--filter sat` run, which missed some of `sv_sat.nika`'s in-file tests.
4. **Change that would have saved most:** the brief lists the package tests already red with the pin, and says that after `nikaia test` the ledgers need `nikaia build` and belong in the commit.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks for the tests already red on the lane's pin.
   - `knowledge: Measuring | the three files of section 7.1 are target/satcomp/{bitvector/9b5f767e…,hardware-verification/d672bdbc…,termination-analysis/ad9eb96b…}.cnf, run by the rod as solver_rod --stats xor:budget=30000 FILE`.
   - `rules-gap`: the issue said "tests pass unchanged" without warning that step 2 changes the search order, and with it some counters.
6. Traps the next builder will meet:
   - Fact: Packages | `nikaia test` in a package rewrites `nikaia.contracts`, `nikaia.derived` and `nikaia.proofs`, and pre-push's `derived` step stays red until `nikaia build` has run and those ledgers are committed with the change.
   - Fact: Packages | a package's lowered Rust after `nikaia test` is at `packages/<p>/target/nikaia/variants/tests/gen/<p>/<p>.rs`, where a function's checked indexes can be grepped.
   - Fact: Tests and the gate | `--filter sat` does not reach every in-file test of `sv_sat.nika` (the hint-chain test missed); run the whole package before trusting counters.
7. For the next builder in the SAT core area:
   - Fact: Measuring | 2026-12-20, a49feede3, rod built by `solver.nika -- build` with the pinned compiler, callgrind to 30,000 conflicts: `propagate_clauses` costs 271/295/375 instructions per propagation (bitvector/hardware-verification/termination-analysis), and the whole search 522/577/680.
   - Fact: Measuring | 2026-12-20: the three callgrind runs (`--branch-sim=yes`) can go in parallel and finished together within one background wait, run as `NIKAIA_RUNTIME_CONFIG=<io-blocking.toml> valgrind --tool=callgrind --branch-sim=yes target/solver-rod/<key>/solver_rod --stats xor:budget=30000 FILE`.
   - Fact: Packages | 2026-12-20, pin 96d83623: `a_bv_bit_atom_is_decided_by_the_sat_core`, `a_bv_equality_of_constants_is_answered`, `a_bv_sat_model_is_checked_by_words` and `a_bv_script_over_the_bound_is_unknown` are red on HEAD (they expect `refuted 1/walk`).
