1. **Most cost:** finding the cause. The issue said `check_async_operands` looked right, so I needed several variants and one trace build to find the text-tier wrap `(async f()).into_either()` that the check sees again after `wrap_item`. The second most was the first version of the test, which ran into two text-tier rustc errors that have nothing to do with async.
2. **Looked up:** the NK2110 site (`check_places.nika`, `check_core_stmt.nika`), `text_tiers.rs` `wrap_item` and the list of wrap method names, and how `check_compare.nika` already recognises a wrap. The brief could have said that the tier pass re-checks a rewritten program.
3. **Checks run:**
   - The probe on the old binary and on the new one.
   - The new test with `--both-settings`, and against `$NIKAIA_OLD`, where it failed.
   - One lower-std cycle, whose fixpoint held.
   - The `async_` filter: 214 passed.
   - `pre-push` and `cargo fmt --check`.

   The trace build was needed. Wasted: the first test version and a `syntax.nika` run with the trace binary.
4. **Change that would have saved the most:** a builder-facts line saying that a checker diagnostic on a shape that holds text should first be suspected of meeting the tier pass's rewritten program.
5. **What the issue lacked:**
   - `wrong I7`: the issue suggested `check_async_operands` as the place to look, but the real cause was the tier wrap.
   - `rules-gap`: the issue did not say that the false refusal depends on the callee's result viewing its argument. That is the minimal condition.
6. **Traps:**
   - `Fact: Core | A check in check_*.nika can see a program after text_tiers wrap_item rewrote it (value.into_either() and the either_* methods), so a pattern match on the original expression shape must see through these zero-argument wraps.`
   - `Fact: Core | Run scripts/syntax.nika with $NIKAIA_OLD, not with a trace build: an eprintln trace pollutes its output.`
7. `Fact: none`
