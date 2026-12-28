1. **Most turns:** finding out why a name bound by `let` lost its lane bound. I matched `Expr::Path`, but a single name is `Expr::Variable`. After that, three build cycles: the let bug, then a moved `Ty?` that drew NK2105, then the untyped-`splat` defect.
2. **What I looked up:**
   - how a single name parses (`Expr::Variable`);
   - how to get an argument's type inside a method check (it isn't available, so I wrote `lanes_counted`);
   - that an item-level constant table can't be written;
   - that `game.nika` measures both CPU levels, and that plain `x86-64` has no SSSE3.
3. **Checks:**
   - Ran: the `lower-std` cycles; `check` on the three tests; `simd` filter at both settings; bless; clippy on both crates; `byte-blocks` tests; pre-push; two `game.nika` runs; `nikaia-std` unit tests.
   - Wasted: the `nikaia-std --lib simd::` run (0 tests); the step-1 commit attempt, refused for a missing `lowered.rs`.
   - Half wasted: the first `game.nika` run, which I measured again after changing the bench.
4. **One change:** the issue could say which CPU levels the README rows measure, and that plain `x86-64` has no SSSE3. Then the fallback's cost, and the run-time detection question, would have been raised before the build.
5. **What the issue lacked:**
   - `wrong I5` (unsure which I-number fits): "a constant table" can't be written: an item-level `comptime` gives NK1127, and an item-level `immutable` isn't built.
   - `rules-gap`: no rule asks an issue that sets a speed figure to say which CPU level it applies to, or what the other levels may cost.
   - `knowledge: Lowering | lowered.rs carries LOWERED_DIGEST, so commit.nika refuses a commit of any lowered file without it`.
6. Traps the next builder will meet:
   - `Fact: Core | A single name in the checker's AST is Expr::Variable(sym, _), not a one-part Expr::Path.`
   - `Fact: Core | A Ty? tested with != null and then moved into a field draws NK2105; test a bool computed first.`
   - `Fact: Lowering | commit.nika refuses lowered/*.rs without lowered.rs (LOWERED_DIGEST names the set), so lowered changes can't be split across commits.`
7. Work area:
   - `Fact: Game benches | nikaia run benches/game/game.nika -- fannkuch-redux measures both --cpu rows in about 3.5 min; plain x86-64 has no SSSE3.`
   - `Fact: Game benches | fannkuch-redux speed, checks off: 111.6 instructions a permutation at x86-64-v3 and 925.8 at x86-64, 590 tokens (2026-11-22, 9cf04add, Nikaia 0.0.1545).`
   - `Fact: Game benches | Written-out constant tables measured 93.1 at v3 but cost 1714 tokens (2026-11-22, run before 9cf04add).`
