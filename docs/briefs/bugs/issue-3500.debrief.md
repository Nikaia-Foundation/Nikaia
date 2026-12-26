1. **Most cost:** the build was correct, but my first probes used `text::digit_value(d)` (about ±1.1M) and an `impl` that writes `self.total`. So the counters stayed checked, and I spent many turns looking for a non-existent bug in my plumbing before I bisected down to a single-grammar file.
2. **Looked up:** ADR-367 D3/D4 text and the `fb_most_steps` 2^60 input bound. I also had to find that D4 has not been built anywhere, that `bp_rule_ranges`/`bp_given` already exist (02eb620ce), and that `grammar` is a reserved word.
3. **Checks:**
   - Useful: the lower-std/build/lower-std cycle twice; the new test on the fixed and the old binary; `tests/compiler --filter fold` and `--filter bounds`; `it fold_counters::`; clippy.
   - Wasted: the second cycle after `nikaia fmt`, because a pure fmt change left the lowered files unchanged. A `--lib fold_bound::` run that matched 0 tests. Pre-push before staging, where every step skipped.
4. **Brief change:** "Before building a bounds feature, write the probe first with small literal-alternative rules (`"4" -> { 4 } | "5" -> { 5 }`), so a range too wide for the solver's bound is not mistaken for a broken path."
5. **Issue:**
   - `wrong I7`: "the rule result's bound in the action walk" is listed under To build, but `bp_rule_ranges`/`bp_given` already did it (02eb620ce, ADR-306 D30).
   - `broke I5`: Done when ("1BRC's sum reaching D4") rests on a D4 nobody has built, and 999·2^60/5 does not fit in i64, so D3 alone can never prove it.
   - `knowledge: Ledger and bounds proofs | A fold counter is proved under D3 only when k·(2^60/least width) + k0·pieces fits the field's type, so a k of a few hundred already needs D4.`
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | An `impl` method of any type in the file that writes a field (`self.total += x`) can make another fold's `acc.total += 4` checked ("a field no rule of its type bounds"), so a probe of a fold counter uses distinct field names and no such method.`
   - `Fact: Ledger and bounds proofs | The old binary already proves `self.f += param` in a method a fold calls (D11 found facts), so a test of D10/D11 growth through a parameter does not show a new fact.`
7. **Work area (Ledger and bounds proofs):**
   - `Fact: Ledger and bounds proofs | Fold counters: crates/nikaia-compiler/src/fold_bound.nika (fb_fold_counters, FbWalk growth/range_of), whose rule ranges come from bounds_proven.nika bp_item_ranges; check one with `target/fast/nikaia check --bounds FILE | grep acc.` (2026-12-20, 305fa1d3).`
   - `Fact: Ledger and bounds proofs | 1BRC's TENTHS is proved within -999..=999, and its sum stays checked until ADR-367 D4 is built (2026-12-20, 305fa1d3).`
