1. **Cost:** very little. The run took about 9 tool rounds; the longest were a 52 s `nikaia build` of the benchmark and four control builds with callgrind.
2. **Looked up:** the game's manifest and callgrind recipe (`build_nikaia` in `benches/game/game.nika`), the D11 paragraphs of ADR-prover-checks-v2, and how a `done` without a commit is reported (from older reports).
3. **Checks:** callgrind on HEAD, objdump, `--bounds`, two `tests/compiler` filters and four variants of the generated Rust. The `short_copy_loop` test was not needed. The control variants mostly repeated what D11 already records from #4349, but confirmed it on today's tree.
4. **One change:** have the brief say "ba07f1d810 landed the fix and its test; re-measure, and if at most 181.5, report done". The prompt listed that commit only as one that names the issue.
5. **Issue:**
   - `wrong I7`: the decision's remedy, `assert_unchecked` where `k` is read, restores nothing (220.4, same as all proved). The Found had already measured an assumption in `proven_index::read`/`slot` without gain.
   - `rules-gap`: the unblocking comment names #4355 as closed, but not that its commit also carried this issue's fix, so a finished issue was queued.
   - `broke I5`: the Found refers to `docs/briefs/fannkuch/issue-4342.fix.diff`, an untracked file missing from this checkout.
6. **Traps:**
   - Fact: Measuring | To compare lowered forms without rebuilding the compiler, copy a program's `target/nikaia/build` and `target/nikaia/gen/<name>/<name>.rs` to the scratchpad, point the `[[bin]]` path at the edited copy, and run `cargo build` with its own `CARGO_TARGET_DIR`.
   - Fact: Core | When an issue is already fixed on `develop`, report `Result: done`, `Files: none`, `Commit: none`, `Pushed: none`, and ask for the close by hand in `Comment: #N`, since only a pushed `Fixes #N` closes it.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | The kept loop-exit check is `loop_exit_checks` in `crates/nikaia-compiler/src/bounds_reasons.nika`, pinned by `tests/compiler/tests/bounds_loop_exit_kept.nika` (ADR-prover-checks-v2 D11).
   - Fact: Ledger and bounds proofs | fannkuch_bytes at x86-64, n 10, overflow checks off: 623,690,730 Ir (171.9 a permutation) with the check kept, about 799.86M (220.4) all proved, with or without `assert_unchecked` (2026-12-23, a4487ff34).
   - Fact: Ledger and bounds proofs | Measure it with game.nika's manifest: `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64`, then callgrind on `game 10` with `NIKAIA_RUNTIME_CONFIG` naming a file with `io-method = "blocking"`.
