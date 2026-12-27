1. **Most turns:** working out the cause before compaction. I set up a scratch sysroot with `git archive` and a copy of the project, then diffed the disassembly to find the repack/unpack instructions. Two dead ends cost turns too: `NIKAIA=target/fast/nikaia` (relative path) failed with exit 127, and `nikaia-std` refused my experimental `unsafe` (`deny(unsafe_code)`). After the wiring I lost one rebuild: calling through a `#[target_feature]` wrapper counted 203.4 instead of 199.4.
2. **Looked up:** the ADR-218 and ADR-371 D2 rule that an intrinsic goes in `crates/unsafe/<name>` with the low-bits layout. Also which files byte-window's commit touched, how `game.nika` builds (`--cpu=x86-64-v3`, absolute `$NIKAIA`), and how a test can build at a given `--cpu` (`target_has_answers_each_named_level_at_build_time.nika`).
3. **Checks run:**
   - `float-lanes`: cargo test (plain and at v3), clippy, fmt, Miri (Stacked and Tree Borrows).
   - `nikaia-std`: clippy at v3 in a scratch target, and the `simd::` unit tests.
   - Workspace clippy, the new test (both settings), pre-push and `game.nika -- n-body`.
   - Wasted: the `simd::` unit tests (0 tests; they were moved to Nikaia), and the `sqrt` fast-path experiment (worse, 201.4).
4. **One change:** the brief should say up front: "a cost that needs `core::arch` goes in a new `crates/unsafe/` crate modelled on `low-bits`; the global target feature does not remove `unsafe`".
5. **What the issue lacked:**
   - `knowledge: Core | std's simd::Fixed is a plain [T; N] with lane-wise ops, so LLVM may scalarize loop-carried vectors.`
   - `rules-gap`: the issue could have named the hot loop's disassembly, or the generated `game.rs` path (`target/game-bench/n-body-safe/target/nikaia/gen/game/game.rs`), as the place to start.
6. **Traps:**
   - `Fact: Core | In Nikaia, 0..4 is inclusive (it indexes 4); a half-open range is written 0..<4.`
   - `Fact: Lowering | An instruction crate's safe fn should call the core::arch intrinsic itself, not a #[target_feature] inner fn: the wrapper inlined late and cost n-body 4 instructions a step (2026-12-15, 20f57c3f).`
   - `Fact: Core | game.nika needs NIKAIA as an absolute path, since it cds into each project.`
7. **Next builder in this area:**
   - `Fact: Benchmarks | n-body: NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/game/game.nika -- n-body; speed.nika 199.4 instructions a step against Rust #9's 196.4, ratio 1.02 (2026-12-15, 20f57c3f; was 249.4, 1.27 at 90191a513).`
   - `Fact: Benchmarks | To test a std change quickly, build the bench project against a scratch copy of crates/ via NIKAIA_SYSROOT=<copy>/crates with RUSTFLAGS='-C overflow-checks=off' and --cpu=x86-64-v3, then count it under callgrind (about 1 minute).`
   - `Fact: Benchmarks | The remaining 1.5 % on n-body is not a compiler cost: speed.nika's fourth sqrt/div group and Rust #9's rsqrt approximation, which ADR-377 D9 refuses; routing sqrt through _mm256_sqrt_pd counted 201.4, worse (2026-12-15).`
