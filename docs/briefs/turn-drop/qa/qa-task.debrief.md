1. **Biggest cost:** hunting a code cause for `brc.nikaia` (swapping `std` and `task-block`, installing rustc 1.97.0, two old-`std`/winnow builds that would not compile) before checking the environment's size.
2. **Lookups:** how `perfgate.nika` launches a row, and the baseline's history through the queue merges, to see which build 16120481 was measured on.
3. **Checks:** useful were the callgrind repeats, `env -i`, the generated-Rust diff, the perfgate and `drive_perf` tests, fails-before, the three-row gate and pre-push; the two old-`std` builds were wasted.
4. **One change to the QA brief:** "For a red perf row, first count the binary as is and under `env -i`, six runs or fewer, and diff the generated Rust before looking for a commit."
5. **Issue:** `knowledge: CI and caches | A callgrind count of a short program includes glibc's scan of the caller's environment, so compare counts only under one fixed environment.`
6. `Fact: CI and caches | nikaia fmt on scripts/perfgate.nika also rewrites two unrelated hunks, so revert them before committing.`
6. `Fact: CI and caches | An older std or winnow pin does not build against the current compiler's output (NK1343), so it cannot be used to bisect a runtime count.`
7. `Fact: CI and caches | Files: scripts/perfgate.nika, benches/perf.baseline; measure: target/release/nikaia run scripts/perfgate.nika -- --only brc.nikaia,check.gate,check.chain (924bd748, 2026-12-23).`
7. `Fact: CI and caches | brc.nikaia: 16.31M with 12.5 KB of environment, 16.15M under env -i (2026-12-23, 3dce78dc6); 16192654 in the gate after the fix, +0.45 % of 16120481 (924bd748).`
7. `Fact: CI and caches | brc.nikaia is roughly 0.25 % higher with rustc 1.100.1 than with 1.97.0, an estimate from few noisy runs (2026-12-23, 3dce78dc6).`
