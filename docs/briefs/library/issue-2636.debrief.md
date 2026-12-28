1. **Cost:** waiting. There were about seven `lower-std`/build cycles; the successful ones took 9 to 14 minutes. The `it` run was at 90+ minutes when the session was cut. I started it once too early and killed it when a dependency probe showed another change was needed.
2. **Looked up:** the pipeline order (parse, tiers, ledger, check, emit), where `Program::of` rebuilds a program, and which entry points parse without it (`specbook.rs`, `sysroot.rs`).
3. **Checks:** old-binary probes, new tests at both settings, 453 call/tuple/argument tests, clippy, `it`, pre-push. Wasted: the first `it`/clippy run and callgrind on `libraries.nika` (over 10 minutes, no figure). `it` never finished `the_compiler_test_package_passes_at_both_settings`; I should have skipped it as `builder.md` says.
4. **One change:** have `builder.md` give the exact `it` command for a parser change, with that `--skip` in it, and say to run it only after a probe through a path dependency.
5. **Issue:**
   - `wrong I7`: steps 2 and 3 expand the spread in the checker and emitter only, but the tiers, keeps and prover also match arguments by position.
   - `wrong I<n>` (I did not look up which rule covers file locations): it names `crates/nikaia-std/src/compiler/`; the files are in `crates/nikaia-compiler/src/`.
   - `rules-gap`: the probe prints without `throws`, now NK2605.
   - `rules-gap`: it does not say whether arguments written before the spread run before its value.
6. **Traps:**
   - Fact: Checker and views | A form whose expansion needs a type is written out by a second read (`CheckFacts.spreads`, `read_spread` in `modules.rs`, `node_numbers.nika`), so later passes see plain calls.
   - Fact: Tests and the gate | A dependency with a shipped `nikaia.contracts` is not checked in the consumer's build, so test a new checker fact through a path dependency, running it twice.
   - Fact: Lowering | A new `ref` field in `ParsedView` adds a lifetime, so the count in `crates/nikaia/src/contracts/mod.rs` must be raised by hand.
   - Fact: Checker and views | `items.first()` hands back an owned `T?`; a function returning `ref T?` uses `items[0]` behind a length check.
7. **Next builder (struct spread, D2 and D3):**
   - Fact: Call spread | Key files are `spread.nika`, `check_spread.nika`, `node_numbers.nika` (`numbers_spread_out`) and `read_spread` in `modules.rs`; `config_arg` in `parser/mod.rs` takes no spread yet.
   - Fact: Call spread | `nikaia test --project tests/compiler --both-settings --filter call_spread` runs the 10 tests, all passing 2026-12-24 at 2be197b0.
   - Fact: Call spread | Cached `nikaia lower` of `examples/1brc.nika` took 40,282,404 instructions against 40,265,417 before (callgrind, 2026-12-24, 2be197b0's tree against caa5888c98); uncached cost was not compared like for like.
