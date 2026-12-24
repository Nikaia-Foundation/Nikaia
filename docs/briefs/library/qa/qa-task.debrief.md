1. **Most cost:** ruling out the batch for `brc.nikaia`. That took the std and `simd.rs` variants and two cold-to-incremental compiler builds (about 6 and 7 minutes). Measuring the baseline's own commit (894bf892a3) first would have made most of the variants unnecessary.
2. **Looked up:** how perfgate builds brc, that CI counts perfgate only on arm64, and which recent commits recorded brc figures.
3. **Checks:** the 894bf892a3, 97c5decdfe and `taskset` runs and the Rust reference rows decided the result. The `simd.rs` swaps and the older-binary comparison added little.
4. **One change:** in `qa-task.md`, for a red perfgate row, say to measure the commit that recorded the baseline on this machine before bisecting.
5. **Issue (the QA input):** `rules-gap`: it gave the red figure, but not the machine or core count the baseline was recorded on.
6. Fact: Core | A perfgate count recorded in a commit message may not reproduce on another machine, so measure that commit here before reading the difference as a regression.
6. Fact: CI and caches | `suite.yml` runs perfgate only on arm64, so an x86_64 row is checked only by local runs.
7. Fact: CI and caches | `brc.nikaia` varies with core count: 16,253,003 on 1 core, 16,278,910 on 2, 16,275,411 on 3 and 16,318,999 on 4, against a limit of 16,281,686 (2026-12-23, 3b72937a).
7. Fact: CI and caches | On the 4-core x86_64 machine, 894bf892a3 counts 16,461,982 against its recorded 16,120,481, and 97c5decdfe counts 16,306,885 against its recorded 15,972,396 (2026-12-23); core count explains only part of that gap.
7. Fact: CI and caches | To measure another commit's brc, `git archive` it, build its compiler with a scratch `CARGO_TARGET_DIR`, and run `nikaia build` on a copy of `target/perfgate/brc/{nikaia.toml,src}` with `NIKAIA_SYSROOT=<archive>/crates`; std from before the winnow-grammar pin move does not build with a newer compiler (2026-12-23).
