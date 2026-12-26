1. **Cost:** reading the emitter (`emit_function`, `emit_core_args`, the list chain) before the first edit. In time: four `lower-std` cycles, two of them wasted, and a 24-minute `it` run.
2. **Looked up:** D36's text (only on `queue/memory-gaps`), how `copies_run` and `consumed_last_uses` work as models, that `Vec` lowers to `block::List`, and what the lowering cache keys on.
3. **Checks:** old/new output on about 40 call shapes, the two new tests, 877 program tests, 463 `it` tests, clippy, pre-push, fixpoint. Wasted: one program-test round (`--skip` is refused) and one `lower-std` run in the foreground, stopped before its time limit. `cargo test -p nikaia-compiler --lib` ran 0 tests, so the kept-ledger test I extended in `sysroot_cache.nika` has never run.
4. **One change:** builder.md should drop `--skip` for `nikaia test` and say to check new `.nika` for refusals before starting the full cycle, which goes on to build after a refusal.
5. **Issue lacked:**
   - `wrong I7`: `into_iter().map().collect()` on Nikaia's list always allocates, so item 3's lowering saves nothing as worded.
   - `broke I9`: item 1 is marked done, but D36 was not on `develop`.
   - `rules-gap`: it does not say whether methods, generic functions, throwing functions and other packages' functions are in scope; all four stay lent and are filed as `Found:`.
6. **Traps:**
   - Fact: Lowering and lower-std | A program's `Vec` is `nikaia_std::block::List`, whose `collect` always allocates; `Vec::from(list)` and `List::from(vec)` hand the same memory over when the list is outside a block.
   - Fact: Lowering and lower-std | A file's cache key holds the contract rows its text reaches, so a new call in one file does not lower the callee's file again.
   - Fact: Tests and the gate | `nikaia test` has no `--skip`, and `cargo test -p nikaia-compiler --lib` runs 0 tests.
7. **Next builder:**
   - Fact: Checker and views | Owned versions (D36) live in `rebuilds.nika`: shape in `rebuilds_shape`, last use in `rebuilding_calls_said`, emission in `emit_owned_for` and `emit_owned_chain`; `nikaia lower --tethers F.nika` prints each call that takes one.
   - Fact: Measuring | Rebuilding a 1000-element `Vec[i64]` costs 1 allocation lent and 0 owned, by `mem::allocations()` in `owned_version_reuse.nika` (2026-12-24, 98cc0e73).
