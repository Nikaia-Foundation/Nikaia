1. **What cost the most:** getting a local winnow-grammar tree into a 1brc program build. Patching the sysroot `Cargo.toml` did not work, nor did a project `.cargo/config.toml`. The fix was a scratch `CARGO_HOME` with a `[patch]`. After that came two variants that moved less data (about 25 min of compare-perf plus 4 builds each), and both were dropped.
2. **What I looked up:** that the winnow-grammar rev is baked into the nikaia binary (`project.rs`, `NIKAIA_RUNTIME_WINNOW_GRAMMAR`); that ADR-325 starts cargo outside the project; brc.nika's build settings and its one-thread config; and that winnow-grammar's PR gate is `scripts/compare-perf.sh`.
3. **Checks:**
   - Useful: callgrind on 1brc (16 and 1 unit, optimized and safe), the per-instruction hot diff, `cargo test --workspace --features rayon`, clippy, fmt and compare-perf.
   - Wasted: the first V2 compare-perf (V2 was dropped anyway), and running count.sh with several names at once (its `set --` clobbers the names).
4. **One change:** have the brief name winnow-grammar's `scripts/compare-perf.sh` as the PR's gate, so that its cut cases are measured before choosing a fix and not after the PR is open.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the fold-guard skip and `fold_in_place_impl` inlining. The cause is `cut_end_pop(&mut ctx)` letting `on_local_copy`'s input escape.
   - `broke I5`: no probe or command for counting a local winnow-grammar tree in a Nikaia program build.
   - `rules-gap`: nothing asks an issue that touches winnow-grammar to name that repo's own perf gate and its tolerance.
   - `knowledge: Core | a program build pins the winnow-grammar rev compiled into nikaia; to test a local tree, use a scratch CARGO_HOME whose config.toml patches the git URL to a path.`
6. **Traps for the next builder:**
   - Fact: Core | A project-level `.cargo/config.toml` is ignored by `nikaia build` (cargo starts in the tools cache, ADR-325); patch winnow-grammar through `CARGO_HOME`'s config.toml instead.
   - Fact: Core | Disk can fall to about 1 GB during a winnow-grammar `cargo test` plus compare-perf (5 GB `debug/`); delete the test target before compare-perf.
7. **For the next builder in this area (Measuring):**
   - Fact: Measuring | 1brc.nika, callgrind `--branch-sim=yes`, 1M rows, `user-pool = 1`, opt-level 3, 2026-12-08, winnow-grammar 3a1f20e: optimized 176.67 Ir a row at 16 units and 163.93 at 1 unit; safe 179.63 at 16 units.
   - Fact: Measuring | The same with winnow-grammar e3201ea (PR #77), 2026-12-08: optimized 169.89 at 16 units and 162.26 at 1 unit; safe 171.95 and 165.33.
   - Fact: Measuring | Any cold call taking `&mut ParseContext` that is inlined into a fold loop defeats `on_local_copy` at 16 units; at 1 unit it is free (163.93 with `on_local_copy`, 163.97 without, 2026-12-08, 3a1f20e).
