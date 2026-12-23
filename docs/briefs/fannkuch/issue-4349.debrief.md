1. **Most time:** re-measuring a fix that was already on `develop`: one 32 s build plus one callgrind run. The run was short; nearly all of it repeated the previous run.
2. **Looked up:** the benchmark's manifest and count recipe (rebuilt from `target/game-bench/fannkuch-redux-unsafe/nikaia.toml`), and how the driver closes issues (`drive_close_pushed`, `docs/supervisor.md`).
3. **Checks:** `bounds_loop_exit_kept` and `bounds_array_moved_items` (both settings), `check --bounds` on `speed.nika`, and one callgrind count. None was wasted, since a739bc079 had merged `develop` into the bounds walk. Wasted: a full diff of the stale unsafe bench source against `speed.nika`.
4. **One change:** the driver should not queue an issue again after a `done` run without a commit. It should close it or flag it for closing by hand; that would have saved this whole run.
5. **What the issue lacked:**
   - `wrong I7`: the 2026-12-20 decision's cause (LLVM loses the range `k < 16`) is false; the unroll hangs on the exit of `flip[i]`'s check.
   - `rules-gap`: no rule says what happens to an issue whose fix landed under other issues' `Fixes`, so it stayed open.
6. **Traps:**
   - Fact: Core | A `done` run without a commit leaves its issue open, because the driver closes only on a pushed `Fixes #N`; say in the report that it must be closed by hand.
7. **Next builder in this area:**
   - Fact: Benchmarks Game | `fannkuch_bytes` at x86-64, n 10, counts 623,664,737 Ir, 171.9 a permutation (2026-12-23, a739bc079).
   - Fact: Benchmarks Game | To count it: copy `speed.nika` to a scratch project's `src/main.nika` with `opt-level = 3`, `codegen-units = 1`, `incremental = false` under `[build.x86_64-linux]`, build with `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64`, run callgrind on `target/nikaia/bin/game 10` with `NIKAIA_RUNTIME_CONFIG` naming a file that holds `io-method = "blocking"`, and divide by 3,628,800 (2026-12-23, a739bc079).
   - Fact: Ledger and bounds proofs | The check kept as a loop's only constant exit is chosen by `loop_exit_checks` in `bounds_reasons.nika` (ADR-prover-checks-v2 D11, ba07f1d81) and pinned by `tests/compiler/tests/bounds_loop_exit_kept.nika`.
