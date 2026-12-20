1. **What cost the most:** run time. Each `check --bounds` of packages/logic takes about 85 s and maps.nika 9 minutes, and ruling out the ledger, the cache, the book and the worklist took one long run each. Finding out that `target/fast/nikaia` was older than d63e6bd93 also cost turns.
2. **What I looked up that the brief could have handed me:** the binary for HEAD (`target/bins/<sha>/nikaia`). Also that `--bounds-trace` skips the kept ledger proof and `rules_check_once`, and searches again from every candidate at the traced body (`rules_traced_body`). The held-rule reuse (#1581, #3326: `rules_held_keep`/`rules_held_drop`) and where the book keeps the found and proven rule sets also had to be found.
3. **Checks:**
   - Useful: probe 1 with and without a trace, `--bounds-trace 5`, the copy without a book, `--asserts`, and comparing the book's found and proven sets.
   - Wasted: the trace on line 686 ("no goal", nothing learned), and probe 2 on its own for 9 minutes. That one belonged in a background run in parallel.
4. **One change:** builder.md should say that a "proved under trace, checked without" defect needs an instrumented build early. A flag would serve too, one that prints which body found a type's held rules in the proof walk. Without one, every check only eliminates and never locates.
5. **What the issue lacked:**
   - `wrong I7`: it suspected state carried from the first proof into the worklist re-proof. The run without a book and the walk keyed afresh show the same failure.
   - `broke I5`: probe 2 had not been rerun on the HEAD the issue was filed against, and it now passes.
   - `knowledge: Ledger and bounds proofs | --bounds-trace makes the traced body search its rules again from every candidate, so "proved under trace" hides a lost held rule.`
6. **Traps for the next builder:**
   - Fact: Core | `target/fast/nikaia` can be older than HEAD; use `target/bins/<HEAD sha>/nikaia`, or rebuild, before you reproduce anything.
   - Fact: Ledger and bounds proofs | Any `--bounds-trace` (even one on another file's line) switches every file to a fresh walk and skips `rules_check_once`. A difference that survives `--bounds-trace 5` is not the ledger or that cache.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Cmd `cd packages/logic && nikaia check --bounds src/main.nika`: 85 s, sv_simplex.nika:2834 checked (2026-12-20, c38a3b427).
   - Fact: Ledger and bounds proofs | `nikaia check --bounds crates/nikaia-compiler/src/maps.nika`: 8m59s, line 347 proved (2026-12-20, c38a3b427).
   - Fact: Ledger and bounds proofs | The book `packages/logic/nikaia.proofs` has `SvSimplex/rules/found` including `length|exam_at|row_at` and `length|exam_at|gcd_at`, which `rules/proven` lacks (2026-12-20, c38a3b427). Compare the two phases first.
