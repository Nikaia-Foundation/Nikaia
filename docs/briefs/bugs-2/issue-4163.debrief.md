1. **Most time:** four build and `lower-std` cycles. One was lost because my own fix used a `??` form the compiler lowered wrongly, and one because my first fix for that missed the named case (`let own = m.get(k)`). A blind `nikaia fmt` also reformatted two files, which I undid by hand.
2. **Lookups the brief could have given:** ADR-285 D27 (the decided type is written out), `open_literal_lists` in `check_numbers3.nika`, and that Kani can be installed here.
3. **Checks:** real `cargo kani` on the issue's two programs and a shapes package, the new tests, 349 `it` tests, clippy, fmt and pre-push (1005 expectations). Wasted: two `test --known` passes on a compiler whose build had failed. After the last test-output correction I reran that test, not the whole pre-push.
4. **One change:** make the cycle command in `builder.md` stop when `cargo build` fails, so nothing after it runs on the old binary.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the Kani loop emission; the checker never handed on the counter's decided type, in any build.
   - `knowledge: Lowering and lower-std | A number's decided type reaches the Rust through number_lets (a let) or unsigned_literals (its literals); a form with no let needs an open_literal_lists entry.`
6. **Traps:**
   - Fact: Probes | Kani installs here with `cargo install --locked kani-verifier@0.68.0` and `cargo kani setup`, and `nikaia test --kani --project P --filter T` then runs it for real.
   - Fact: Lowering and lower-std | A failed `cargo build` leaves the old `target/fast/nikaia` in place, so probes after it show the old behaviour.
   - Fact: Core | A `for` head in a `.nika` test that uses the inclusive `a..b` needs `// the end included` at its line end, or `range_spelling` turns red.
7. **Same work area:**
   - Fact: Kani mode | `kani_loop` in `emit_stmt.nika` decides whether a loop gets an invariant or is unwound; `bounding_loop_invariant` in `bounds_walk.nika` finds the facts.
   - Fact: Kani mode | Kani 0.68 has no loop contract for `RangeInclusive` (E0277), so `for i in a..b` is unwound (2026-12-23, 0318a0a7).
   - Fact: Kani mode | One program under `nikaia test --kani` took 30 s up to its build error (2026-12-23, on 50e5e4a1); passing runs were not timed.
