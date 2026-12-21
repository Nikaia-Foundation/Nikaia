1. **Most turns:** the test probe. The issue's probe wasn't valid Nikaia, and `main` gets no harness, so the first version showed "proved" before the fix and never reached par. A precondition guarded inside a lambda then drew NK1300. Second: `nikaia fmt` rewrote all of `emit_core_calls.nika` into the old if-shape, so I rebuilt my edit from HEAD by hand.
2. **Looked up:**
   - When the emitter writes a Kani harness (`kani_all_proved` in `emit_function.nika`: it needs a proved site, and an assert alone gives none).
   - That `rt::caught` already has a `cfg(kani)` arm.
   - That `host.overlaps_user_code()` already chooses the sequential par lowering (ADR-235 D1, ADR-372 D7).
3. **Checks:**
   - Ran: two bare `cargo kani` harnesses (rayon, then plain `catch_unwind`), the fails-before on the old binary, one build cycle, 5 filtered tests, clippy on `nikaia-compiler`, pre-push twice.
   - Wasted: the first pre-push, red only because I hadn't staged the digest change in `lowered.rs`. Also the first version of the test, which had no harness reaching par.
4. **One change:** builder.md should say that `lowered.rs` (`LOWERED_DIGEST`) always goes in `Files:` with a changed lowered file, and that `nikaia fmt` must not run on `crates/nikaia-compiler/src/*.nika` in place.
5. **What the issue lacked:**
   - `broke I5` | the probe was not valid Nikaia (`Int` NK1135, two-argument `print` NK1101, catch on an infallible collect NK1134), and its par walk sat in `main`, which gets no harness.
   - `wrong I7` | the suspected intrinsic was really `std::panic::catch_unwind`, not anything in rayon itself.
   - `knowledge: Core` | a Kani harness exists only for a function with a proved arithmetic, index or negation site, never for `main`.
6. **Traps for the next builder:**
   - `Fact: Lowering | a lower-std that changes any lowered file also changes LOWERED_DIGEST in crates/nikaia-compiler/src/lowered.rs, which must be committed, else lowered_digest_names_its_set fails in pre-push.`
   - `Fact: Core | nikaia fmt on crates/nikaia-compiler/src/emit_core_calls.nika rewrites the whole file (old if-shape); format a scratch copy and carry only your hunks over.`
   - `Fact: Core | a Kani test needs a non-main function with a proved site (arithmetic, index or negation) whose harness reaches the code under test; an assert alone gives no harness.`
7. **Kani work area:**
   - `Fact: Kani | kani-compiler 0.68.0 panics at intrinsics.rs:243 on any std::panic::catch_unwind (bare harness, 2026-12-20, commit f707ec9f); rayon can't be checked, so the Kani mode emits par_iter/par_pieces as the sequential lowering (EmitState::par_on_cores in emit_core_calls.nika).`
   - `Fact: Kani | check one test with target/fast/nikaia run tools/kani.nika -- NAME; a_par_map_is_verified_by_kani gives "proved: 3 harnesses" (2026-12-20, f707ec9f).`
