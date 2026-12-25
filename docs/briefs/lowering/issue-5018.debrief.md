1. **Most time:** cold `lower-std` timing. Two rounds were thrown away (kept walks in the user cache, then the new binary on HEAD's tree), about 30 minutes, before the valid 30-minute round. Next: pre-push run twice (about 15 minutes each), the second only because `walk-version` was red.
2. **Looked up:** how the prover reads `outside` and the ledger's `requires`; what `InternerContext` offers (its source is in the winnow-grammar checkout); the `WALK_VERSION` rule; the cold-run recipe, which sat only in #5017's report.
3. **Checks:** build, `lower-std` fixpoint, clippy, `it` prove/contracts (186), program tests by filter, pre-push, a by-hand equality check of the summaries, byte comparison of the output. Wasted: the first timing rounds and the first full pre-push; `--only walk-version` would have shown the red in seconds.
4. **One change:** put a ready cold A/B recipe in `builder.md` (or a script): empty `XDG_CACHE_HOME`, fresh salt, each binary on its own sources, three interleaved rounds.
5. **Issue lacked:**
   - `wrong I7`: "the same checked facts" is false; units are checked again after `throws` where a unit catches, and `facts.outside` then differs in every unit of the compiler package.
   - `rules-gap`: a *Done when* on a lap time should name the cold-run recipe and the number of rounds.
   - `knowledge: Ledger and bounds proofs | The prover reads ProverOutside only by keyed lookup: a call path the unit writes, a method the checker resolved, or a field of a struct it resolved.`
6. Traps:
   - Fact: Measuring | A fresh `NIKAIA_LOWER_CACHE_SALT` is not cold, since `~/.cache/nikaia/walks` survives it: give each run an empty `XDG_CACHE_HOME` and each binary a tree of its own sources.
   - Fact: Core | Any edit to `bounds_*`, `prove*`, `fold_bound*` or `emit_locals*` `.nika` needs a `WALK_VERSION` raise (`y` where kept walks still hold), so raise it before the last build.
7. Next builder:
   - Fact: Ledger and bounds proofs | Key files: `contracts/panics.rs` (`infer`, `with_summaries`), `contracts/mod.rs` (`InferHost`), `ledger_items.nika` (`ledger_infer_package`, `ledger_requires`), `prove_run.nika` (`prove_still_holds`).
   - Fact: Ledger and bounds proofs | Compiler package, cold `lower-std` with `NIKAIA_LOWER_TIMES=1`, 4 cores, mean of 3 rounds, 2026-12-24: `panics` 54.3 s at e520d341f and 40.3 s with 1408bd7c5's change (timed before its `WALK_VERSION` raise); single laps vary by up to 7 s.
   - Fact: Ledger and bounds proofs | `NIKAIA_PROVER_COUNTS=1` counts the prover's work without timing it: over a cold `lower-std`, claims asked a second time went from 127 to 86 (2026-12-24, e520d341f against 1408bd7c5's change).
