1. **What cost the most:** step 4. I tried three Nikaia forms (an `async` call, `par_iter`, a test place) to get a Kani harness that enters a task block, and each took a `nikaia test --kani` run of about 2 minutes. None works: an `async fn` gets no harness, `par_iter` crashes kani-compiler, and a test place enters no block. After those, getting the `async` probe past the refusals (`join`, catch, `??`) cost the most turns.
2. **What I looked up:** that Kani mode writes harnesses only for sync functions with contracts (ADR-proof-kani-v1 D7). I also looked up how `par::in_block` lowers, and that `tools/kani.nika` takes only a relative `--project` path. The brief could have said all three.
3. **Checks:**
   - Useful: the Rust probe crate, run native and under cargo kani (29 s); `check-unsafe-crates.sh`; Miri run by hand; `kani_driver_names_a_refusal` and `kani_mode_off_writes_the_same_rust`.
   - Wasted: the `async` and `par_iter` runs, which only showed that no harness can enter a block, and the first `check-unsafe-crates.sh` run, which failed because cargo-miri was missing.
4. **One change:** a step that orders a `tests/compiler` Kani test should first say which Nikaia form yields a harness for the shape it asks about (here, inside an entered block), or say that none exists.
5. **What the issue lacked:**
   - `broke I5`: step 4 gives no probe showing a Kani-mode harness can enter a block. The supervisor's comment assumed one could.
   - `rules-gap`: no rule asks the issue to say which compiler path the test reaches (an `async fn` gets no harness).
   - `knowledge: Core | check-unsafe-crates.sh needs cargo-miri: rustup component add miri rust-src --toolchain nightly.`
6. **Traps:**
   - Fact: Core | `tools/kani.nika --project` must be a path relative to the working directory below it; an absolute path is refused.
   - Fact: Lowering | Kani mode writes no harness for an `async fn`, so a Nikaia program cannot reach code run inside `task_block::enter` through `nikaia test --kani`.
   - Fact: Lowering | `par_iter().map(..).collect()` lowers to `nikaia_std::par::in_block` (rayon), and kani-compiler 0.68 panics at `intrinsics.rs:243:17` on it.
7. **For the next builder in this area:**
   - Fact: Kani proofs | Under `cfg(kani)` task-block's `Where::allocate` returns `Global.allocate(layout)` and `take_space` returns early, so the block filter stays 0 (`crates/unsafe/task-block/src/lib.rs`, 73ba188f).
   - Fact: Kani proofs | Probe in a scratch Rust crate: `map_table_with_capacity::<(i64,i64),raw::Block>(1)` plus `find_or_insert` inside an entered block gives native `held()` 65536. Under `cargo kani --cbmc-args --max-field-sensitivity-array-size 1024` with `ulimit -v 8000000` it fails 0 of 7150 checks, `held()` 0, in 29.2 s (2026-12-20, e3b841954 plus the change).
