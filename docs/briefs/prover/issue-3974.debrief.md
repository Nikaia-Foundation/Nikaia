1. **Most time:** working out how to time `bounds::found` for one file. `NIKAIA_LOWER_TIMES` does not time it, my first two builds hit warm caches (11 s, then 34 s), and `Parsed` has no path to print, so I needed a temporary print and a rebuild.
2. **Looked up:** how to make a run cold (a fresh `XDG_CACHE_HOME` and `NIKAIA_CACHE_DIR` as well as `NIKAIA_FRESH_WALKS`), and which env var times which pass. The brief could have handed me both.
3. **Checks run:** a fresh-walk `check` and a warm `build`, which were wasted (they hit cached walks). Then a cold `build`, the timed cold `build` and a `diff -q` of `nikaia.proofs`, which were useful. The rebuild with the temporary print cost one build cycle, plus one more to restore the binary.
4. **One change:** a builder.md line saying that a performance issue's headline figure is measured again on HEAD before anything is planned, with the command for a cold run. That would have cut the run to about 5 turns.
5. **What the issue lacked:**
   - `wrong I5`: the 54 s figure (5e843315) was out of date. The issue's own 2026-12-18 comment hinted at that (a cold run of the package took about 90 s), but the *Done when* was not measured again.
   - `rules-gap`: no rule asks an issue whose cost may have changed to state its figure again after later commits in the lane.
   - `knowledge: Ledger and bounds proofs | NIKAIA_FRESH_WALKS alone is not cold: a fresh XDG_CACHE_HOME and NIKAIA_CACHE_DIR are needed too, or a build of packages/logic takes 11 s from caches.`
6. **Traps for the next builder:**
   - Fact: Ledger and bounds proofs | `bounds::found`'s time per file is not printed by any env var (`NIKAIA_LOWER_TIMES` times only the ledger passes), and `Parsed` holds no path, so a temporary timing print has to name the file by `program.items.len()` or by a function name.
   - Fact: Core | A performance issue's figure is measured again on HEAD with fresh caches before building, because work in the same lane often meets its target in the meantime.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Cold build of packages/logic: `rm -rf target; XDG_CACHE_HOME=$fresh NIKAIA_CACHE_DIR=$fresh NIKAIA_FRESH_WALKS=1 nikaia build` in a copy of the package, 33.6 s in all on 4 cores (2026-12-18, 2547bf76a).
   - Fact: Ledger and bounds proofs | `bounds::found` (found walk) of sv_simplex.nika takes 3.2 s cold with the committed book, every other file at most 2.7 s, against 53.7 s on 5e843315 (2026-12-18, 2547bf76a, an `Instant` print around `found_walked` in `crates/nikaia/src/bounds.rs`).
