1. **What cost the most time:** the two `game.nika -- n-body` counts (several minutes each) and the 50M-step output comparison (about 7 minutes). I also edited `speed.nika` while the baseline count was still running. It only came out right because that count had already built the old program (1303 tokens, 199.4).
2. **What I had to look up:** that 2845a29e2 was already on local `develop`, and that the existing `simd_shuffle_with` test already covered float lanes. I also read Rust #9's `kernel` to find the `hadd`/`permute2f128`/`blend` order, and checked the `known/` README convention. The brief could have handed me the lane-index mapping of `hadd` as `shuffle_with`.
3. **Checks run:** the baseline count, `--known`, `fmt`, the 1000- and 50M-step output comparison, the new count, `objdump`, and pre-push for each commit.
   - Partly wasted: the 50M-step run. A run of 1M or 5M steps would have shown the same thing at a tenth of the cost.
   - Not wasted: the baseline count, though the issue's own 199.4 figure would have done.
4. **Change that would save the most:** builder.md should say "never edit a file that a background measurement is reading; work on a scratch copy until the count ends".
5. **What the issue lacked:**
   - wrong I7: it names `crates/nikaia-std/src/compiler/check_simd.nika`; the real file is `crates/nikaia-compiler/src/check_simd.nika` (a comment already said so).
   - rules-gap: items 1 and 2 were already built by a dependency's commit, and the issue's text did not say so; only the supervisor's comment did.
   - knowledge: Measuring | `nikaia test --known` also lists any issue whose number appears in a known test's title, so "Rust #9" in the title produced a spurious "#9 may be fixed" line.
6. **Traps for the next builder:**
   - Fact: Core | `game.nika` builds the bench program while it runs, so editing that program during a background count can mix the old and new versions into one figure.
   - Fact: Measuring | A `shuffle_with` with constant indices on `Fixed[f64, 4]` lowers to `vhaddpd`, `vperm2f128` and `vblendpd` (checked with `objdump` on `target/game-bench/bin/n-body-safe.x86-64-v3`).
7. **For the next builder in this area:**
   - Fact: Game benchmarks | Measure with `nikaia run benches/game/game.nika -- n-body`, about 5 minutes. n-body `speed.nika` counts 165.4 a step against Rust #9's 196.4 and Rust #3's 274.4 (2026-12-15, 56c93ce4).
   - Fact: Game benchmarks | A four-lane `sum()` adds `(x + y) + (z + 0)`, so a sum rebuilt from shuffles in that order keeps the output identical bit for bit.
