1. **What cost the most:** three build cycles of about 10 minutes each. The first draft refused a correct line in `text_tiers.nika`, and I only saw it in the new binary's `lower-std`. The third cycle was only for the wording of the message.
2. **What I looked up:** the Part I 6.5 rule (a `let` over a place is a view; taking a value out is written `remove`, `drain` or `.clone()`). I also had to find which check raises NK1131 for an element: `check_takes.nika` `an_element_given_away`, called from `check_arm_leaves.nika`. And `probe.nika --file` refuses a path outside the checkout.
3. **Checks run:** the probe matrix on the old binary (useful: it showed the cause was a move, not a lend), three cycles, the new test on both settings and on `$NIKAIA_OLD`, the `element` (119) and `ownership` (60) filters, the 12 NK1131 `.stderr` tests, and pre-push. Wasted: `--bless`, which writes no `.stderr` for a refusal, and the third cycle, which I could have avoided by checking the existing wording first.
4. **One change:** facts should say that a refusal test's `.stderr` is copied from `nikaia test` output, since `--bless` does not write it. They should also say to grep the existing `.stderr` files for the message's wording before the first cycle.
5. **What the issue lacked:**
   - wrong I7: the suspected `check_facts.nika lent_fields` cause was false. The lowering moved the field (`E { v: read(&ns,0).raw }`, no `&`).
   - broke I5: the probe said "make as above" instead of giving `make` in full.
   - rules-gap: the issue did not name the twin `E { v: ns[0] }`, which already draws NK1131. That twin was the quickest pointer to the fix.
6. **Facts for the next builder:**
   - Fact: Probes | `scripts/probe.nika --file` takes only a path below the working directory, so a scratchpad probe is run with `target/fast/nikaia run F.nika` from its own directory.
   - Fact: Core | `nikaia test --bless` writes no `.stderr` for a refusal test, so build the file from the test's failure output, with `\t` turned back into a tab.
   - Fact: Lowering and lower-std | A widened checker refusal shows its false refusals in the compiler's own `.nika` only at the new binary's `lower-std`, so narrow the change before the first cycle and probe what the compiler's code does with the same shape.
7. Fact: none
