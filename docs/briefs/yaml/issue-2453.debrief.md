1. **Most cost:** the bounds regression after rewriting `fold`. The full package test run takes about 2 minutes, and I needed about 6 small `check --bounds` probes to learn that the slices were what proved `fold`, then reverted it. The baseline callgrind (about 3 minutes) was cheap by comparison.
2. **Looked up:**
   - ADR-374 D3/D4/D6 and ADR-grammar-input-v1 D2.
   - That `forward(bytes:)` and `between` are built: `text_pos.rs`, where `forward_bytes` is an addition plus one boundary test.
   - The `?? return` form.
   - How `bench.nika` builds a program: I copied its manifest into a script of my own.
   - The yaml bounds test and its "no index stays checked" policy.
3. **Checks:** callgrind before and after, cmp of the outputs, the package tests twice, bounds `--bless`, pre-push. Wasted: the first full package run with the `fold` rewrite. A `check --bounds` of `src/main.nika` alone would have shown the regression in seconds.
4. **Change that saves the most:** builder.md or facts should say: "a change to `packages/yaml` (or any package with `tests/bounds.nika`): run `check --bounds` on its source first, because the expectation allows no checked index and also records line numbers."
5. **What the issue lacked:**
   - `wrong I7`: from_utf8 is 2.45 % of `large`, not 5 % under the readers. `block` is 0.20 %, `fold` none, and 1.55 % is the grammar's captures over `Bytes`, checked by design (ADR-grammar-input-v1 D2).
   - `broke I7`: "hand them Pos from the grammar (D7)" was unchecked. The readers get a String from an event field, and D6 forbids keeping a Pos in a field.
   - `rules-gap`: the issue did not name the package's bounds test as a constraint of its *Done when*.
   - `knowledge: Measuring | an events.off build for callgrind needs only a scratch project with bench.nika's [build] table and a path dependency on packages/yaml, not the whole bench.nika run`.
6. **Traps:**
   - Fact: Probes | The bounds prover takes facts from a checked slice `bs[a..<b]`, so replacing a slice with a call can leave nearby loop indexes checked; run `nikaia check --bounds FILE` before and after.
   - Fact: Core | A package's `tests/bounds.stdout` records line numbers, so any added line shifts it; re-record it with `nikaia test --filter bounds --bless` and confirm the diff is only line numbers and counts.
