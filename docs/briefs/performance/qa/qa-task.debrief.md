1. **Most time:** waiting on rebuilds and tests (the `it` `emit lower` filter alone took 1095 s), then one read of the roughly 27,000-line unproved listing.
2. **Looked up:** which short-check steps run after a red one (`drive_watch_tests`), and why the `benches/wasm/nikaia/*` files are refused (`wasm.nika` writes their manifest and `count.nika`).
3. **Checks:** `unproved.nika --check`, the `owned_version`, `tether` and corpus tests, clippy and `pre-push` were useful. `it -- emit lower` added little for a guard-only change. My filter for the corpus test was luck: it matched `tether`.
4. **Best change to the brief:** have the input print the failing sites (file:line and reason), not only per-file counts.
5. **Missing from the brief:**
   - rules-gap: the input did not say that the round's test selection skips the corpus test when only `benches/*.nika` changed, so a red from the unpushed `benches/wasm` commit was hidden.
   - knowledge: Core | A guard before a closure does not prove `list[0]` inside it; bind the element before the closure.
6. Traps:
   - Fact: Core | A new `.nika` under `benches/` or `examples/` changes the expected output of `corpus_shares_one_undecided_value_and_needs_no_tether` if it is refused when checked on its own, so run that test.
   - Fact: Core | The unproved ratchet counts every `+= 1` in a loop, so count with `.filter(..).count()` or a list's `.len()` instead of a mutable counter.
7. Fact: none
