1. **Most turns:** rebuilding the issue's measuring setup. I had to work out the probe project layout, the `[build]` table, the `--cpu` flag and how to run callgrind from `game.nika` and an earlier commit message. Then I lost a round to a sed quoting slip and to a first micro-loop whose table was trivial.
2. **Looked up:** the bench build recipe (manifest table, `RUSTFLAGS`, `--cpu=x86-64-v3`, how Ir a permutation was computed). Also that Nikaia has no `i8` type and no scalar `u8.min`; the test draft drew NK1135 and NK1210 for these.
3. **Checks:**
   - Useful: callgrind on the micro-probes and on the `speed.nika` variants, before and after; the test with `--both-settings`; Miri; clippy for x86-64 and aarch64; `pre-push`.
   - Wasted: `cargo build -p nikaia`, since only Rust std changed and programs build against the working tree's std. The first aarch64 check also finished cached in 0.19 s and proved nothing until I touched the file.
4. **One change:** give perf issues on game benches a ready "measure" line, meaning the exact build and callgrind command and the baseline figure at HEAD.
5. **What the issue lacked:**
   - `wrong I5`: its figures (168.2 against 80.6) came from an older `speed.nika`; at 84998f2cc the same change counts 122.5 against 68.9.
   - `broke I5`: it had no runnable probe. "In place of `back & low`" no longer matches HEAD, whose `speed.nika` has no `& low` (84998f2cc dropped the mask).
   - `rules-gap`: no rule says how a cost-only defect satisfies the known-defect step (I5a), since no output shows a cost.
   - `knowledge: Measuring | a std Rust change needs no compiler rebuild to measure: probes built with $NIKAIA_OLD pick up the working tree's nikaia-std.`
6. Traps:
   - `Fact: Probes | Nikaia has no i8 (Part I 2.2) and u8 has no scalar min/max (NK1210), so a simd test compares lanes against if-expressions over u8.`
   - `Fact: Measuring | the cost of a simd loop shape shows only in the full speed.nika flip: a short lookup loop with min(low) stayed at 4.5 Ir a turn while speed.nika paid 122.5 against 68.9 a permutation (2026-12-21, 84998f2cc).`
7. Same work area:
   - `Fact: Measuring | a game probe is a project with [build.x86_64-linux] opt-level 3, codegen-units 1, built with RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3, then valgrind --tool=callgrind BIN N and reading Collected.`
   - `Fact: Measuring | fannkuch-redux speed.nika counts 249.8M Ir at n 10 at x86-64-v3, 68.9 a permutation (2026-12-21, 84998f2cc); with back.min(low) in both flips 273.7M after 7f1c18c3, 444.2M before.`
   - `Fact: Measuring | byte_blocks::lanes16 in crates/unsafe/byte-blocks/src/lib.rs is the one-register route for Fixed[u8,16] ops; an op left on array::from_fn (wrapping_mul still is) splits a loop-carried vector, as max did at 20 Ir a turn against 5.5 routed (2026-12-21, 7f1c18c3).`
