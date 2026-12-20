1. **Most cost:** setting up the Kani crate on `nikaia_std` by hand. The `nikaia_std` build takes about 100 s. `--harness h` matched every harness by substring until I added `--exact`. My harness-cloning script also produced duplicate definitions once, and that cost a rerun.
2. **Looked up:** how the earlier run built its crate (from the #3869 report); the goto-instrument flags Kani passes (`--verbose`); CBMC's dfcc sources at their release tag; where the emitter writes the invariant (`kani_loop` in `emit_stmt.nika`); and ADR-proof-kani-v1 D2–D5. The brief could have handed over the crate recipe and the ADR's D2 line.
3. **Checks run:** variants in plain Rust (useful: no `nikaia_std`, fast); the `nikaia_std` crate as lowered, with closure, rebinding, `loop_modifies` and weakened variants; gdb with `catch throw`; the `--function-inline` instruction count. Wasted: one run with a filter that was too loose and one with substring-matched harnesses.
4. **One change:** a Kani section in builder-facts-lookup holding the scratch-crate recipe (`nikaia-std` path dependency, `Cargo.lock` copied in, `-Z stubbing --exact --harness`, `ulimit -v`).
5. **The issue:**
   - `broke I5`: the Found gave no crate or command recipe for the probe.
   - `wrong I7`: the cause is CBMC's `dfcc_infer_loop_assigns_for_function`, which inlines every call; it is not Kani's write-set inference over BTreeMap code.
   - `rules-gap`: the supervisor's step 2 conflicts with ADR-proof-kani-v1 D2 ("the mode rewrites no loop"), and nothing flagged that.
6. **Traps:**
   - Fact: Probes | `cargo kani --harness NAME` matches every harness whose name contains NAME; add `--exact`.
   - Fact: Probes | run `cargo kani` under `ulimit -v 9000000`, since goto-instrument can take the shared machine's 15 GB.
7. **Kani lane:**
   - Fact: Kani | goto-instrument 6.11 (`--dfcc --apply-loop-contracts`) inlines every call of a function that has a loop carrying an invariant (`dfcc_infer_loop_assigns.cpp:342`), then computes dominators with a set per instruction, so memory is quadratic. `mapped` grows from 278 to 118,091 instructions (2026-12-19, develop bb1090cbe).
   - Fact: Kani | an immediately called closure that makes the loop's changed names its own locals and hands them back verifies under Kani 0.68 (43 s); without the write-back it fails falsely through may-alias (2026-12-19, bb1090cbe).
   - Fact: Kani | Kani main pins CBMC 6.11.0 with an identical `call_goto_instrument.rs`, so building Kani from source does not change goto-instrument faults (2026-12-19).
