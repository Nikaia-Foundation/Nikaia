1. **Most cost:** build cycles: lower-std, build, lower-std, about 3 rounds for the store. After that, three game.nika counts. One count was lost because my grep dropped the table rows, which start with `|`. Another went to a branch-free `lookup` fallback that I put back.
2. **Looked up:**
   - how `load` is checked and proved (`simd_loads`, `bounding_word_inside`, `load_proven`);
   - the `&mut *` form for a `mut` parameter in emit_core_places;
   - test file formats (`.bounds`, `.stops`);
   - the README column meanings;
   - that constant shuffle indices must be written inline.
3. **Checks run:** the probes p1–p5; the simd_store tests; `--filter simd`; the old binary; clippy; proven-index tests; pre-push; fmt; three game.nika counts. Wasted: the first count (the speed build failed on NK1154/NK1298, found only inside game.nika) and the branch-free count. Running `nikaia check speed.nika` before game.nika would have caught that build failure first.
4. **One change:** the brief should say to check a bench program with `nikaia check` before running game.nika. It should also say that game.nika's rows go to stdout starting with `|`, so no filter may drop them.
5. **What the issue lacked:**
   - `wrong I5`: the probe uses `print(a,b,c)` (NK1101), `simd::Fixed.splat` (NK1245) and `Vec.filled` (not declared).
   - `broke I2`: the test against `load_be` needs ADR-377 D11, which is not built, and the issue does not say so.
   - `rules-gap`: D14's example implies `load` takes a `Vec[u8]` and an `Array[u8, M]`, and the issue's *To build* does not say so.
   - `knowledge: Lowering | a proved store into a mut parameter needs &mut * (changes_in_place), as emit_core_places does.`
6. Facts:
   - `Fact: Syntax gaps | a simd shuffle's indices must be a Fixed::from([...]) written inline in the call; a let-bound vector is NK1298.`
   - `Fact: Syntax gaps | char literals in a Fixed[u8, N] list are NK1154; write byte values, and nikaia fmt then puts one per line.`
   - `Fact: Core | Lanes has no lane(i) (NK1171); read it with min_lane()/max_lane().`
7. Facts for the work area:
   - `Fact: Game benchmarks | count with PATH=$PWD/target/fast:$PATH target/fast/nikaia run benches/game/game.nika -- reverse-complement; the rows are stdout lines starting with "|".`
   - `Fact: Game benchmarks | reverse-complement speed.nika with checks off, 2026-12-06 at 94192f6ec: x86-64-v3 8.1 a letter (4.20x Rust entry 1), x86-64 20.7 with 0.58 mispredicted.`
   - `Fact: Game benchmarks | at x86-64 the scalar fallback of byte-blocks::lookup branches on each lane; branch-free it was 25.3 a letter and 0.015 mispredicted (2026-12-06), not committed.`
