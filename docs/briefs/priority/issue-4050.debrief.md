1. **Most time:** the bisect builds, not the turns. Three `cargo check` runs (1.93, 1.95, then 1.96 and 1.97) and one 4-minute release build on 1.96. Also time spent waiting on the background tasks.
2. **Looked up:** where 1.88 is written. That is the 26 manifests, `RUST_FLOOR`, its Rust test in `it/traits.rs`, the orchestrator's refusal text, `rust-toolchain.toml`, Part III, ADR-305, ADR-288 D27 and the ADR index. The issue named only some of these. I also found that `check-floor.sh` lists the removed crate `nikaia-logic`.
3. **Checks run:** `cargo check` per version, a release build and hello world on 1.96, a refusal run on 1.95, the floor test, the orchestrator's `project::` unit tests, clippy and pre-push. The 1.93 check was mostly wasted: going straight to 1.95/1.96 would have done.
4. **Change that would have saved the most:** say in the brief that `cargo check` decides a type-error floor. A full build is needed once, at the chosen version only.
5. **What the issue lacked:**
   - `broke I3`: it did not list every place that holds the floor (the Rust test, the refusal message, ADR-288, the ADR index, `rust-toolchain.toml`).
   - `rules-gap`: it did not say that `check-floor.sh` names a removed crate and misses `nikaia-compiler`.
   - `knowledge: CI and caches | rustup installs a toolchain by version through the proxy in under a minute with --profile minimal.`
6. **Traps:**
   - `Fact: Core | toolchain_is_new_enough_as's refusal text in crates/orchestrator/src/project.rs states a reason for the floor; recheck it whenever RUST_FLOOR changes.`
   - `Fact: Core | it/traits.rs asserts the literal RUST_FLOOR value, so raising the floor edits that test too.`
7. **Fact for the next builder:** `Fact: CI and caches | Rust floor (2026-12-18, at 754825d10): cargo +V check --release -p nikaia --target-dir target/floor-check fails on 1.95.0 (226 errors in the generated code under lowered/, proven::read inference) and passes on 1.96.0; the 1.96 release build took 4m21s and needed 826 MB of target/floor.`
