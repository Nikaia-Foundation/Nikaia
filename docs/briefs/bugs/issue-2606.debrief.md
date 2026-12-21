1. **Most turns:** writing the test. My first version mixed sized and unsized walks (NK1154, refused on purpose). Then `sum()` on a held walk over open numbers failed in rustc for an unrelated reason. Both cost build-and-test rounds. The dead end of editing `check_numbers3`, then reverting it, cost another cycle.
2. **Looked up:** the existing `__NikaiaOneOf` / `plain_variants` mechanism (ADR-chain-loop-v2 D7, `emit_plain_variants` in `emit_core_calls.nika`). I also looked up the callee names in `facts.method_callees` (`Vec::par_iter`, `Seq::map`), and how `par_iter` lowers at `user-code: yes` vs `no` (`nikaia_std::par::iter`). And I found that rayon walks cannot be boxed, so the issue's "box them" hint does not apply.
3. **Checks:** issue probe on `$NIKAIA_OLD`; fails-before run; two build cycles with the fixpoint; the new test with `--both-settings`; filters `par_iter`, `chain` and `joined`; fmt and clippy on nikaia-std; pre-push; the two red expectations checked against the old binary. Wasted: the `check_numbers3` cycle. Also the `nikaia fmt` scratch diff: pre-push's fmt was green anyway, and the scratch diff mostly showed formatter noise that is already in HEAD.
4. **One change:** name the mechanism the fix should extend (`emit_plain_variants` / ADR-chain-loop-v2 D7) in the brief's *Locations*. That would have saved the search for how lists of walks are already joined.
5. **Issue:**
   - `wrong I7`: the suspected cause ("no boxing of the closure types") is false for par walks. Rayon's `ParallelIterator` is not dyn-compatible, so the fix is a nested `rayon::iter::Either`.
   - `broke I7`: the issue does not name the sequential twin (`iter().map` already works through `__NikaiaOneOf`) as the path to extend.
   - `rules-gap`: the untyped-lambda-list form of the same decision, left as a Found.
6. **Facts:**
   - `Fact: Core | pre-push's expectations step was already red on develop at bc0325dfc (let_moved_read_again, a_moving_field_taken_out_of_a_parameter_still_keeps_it); check a red expectation against $NIKAIA_OLD before treating it as yours.`
   - `Fact: Core | nikaia fmt on emit_*.nika moves a closing brace after a return out one level, already ~117 sites in HEAD; trust pre-push's fmt step, not a scratch fmt diff.`
   - `Fact: Lowering | commit.nika restages LOWERED_DIGEST for the committed set itself, so lowered.rs with only a digest hunk can go under Files:.`
   - `Fact: Lowering | probe.nika --file refuses a snippet outside the working directory; run target/fast/nikaia run on a scratch project instead.`
7. **Work area:**
   - `Fact: Emitter (one-of variants) | Lists, ifs and matches whose arms are walks of differing Rust types go through emit_plain_variants (sequential, __NikaiaOneOf) and emit_par_variants (par, nikaia_std::par::left/right Either), both in emit_core_calls.nika; emit_expr.nika wraps each arm by walk.plain_variants (2026-12-20, ac6d7bac).`
   - `Fact: Emitter (one-of variants) | Mixing sized (map) and unsized (filter) walks in one list is NK1154 on purpose, so a test keeps all arms one kind (2026-12-20, ac6d7bac).`
