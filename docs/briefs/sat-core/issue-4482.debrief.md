1. **What cost the most:** the second cause. After the fact-cap fix, the package still lost its rules. It took three diagnostic compiler cycles of about 10 minutes each (temporary `eprintln` in `rules_capped_holds`) to learn that the walk on the proofs book alone had been adopted. Running `--search-unproved` first would have shown it in one run.
2. **What I looked up that the brief could have given:** how the book-alone walk is adopted (ADR-270 D19, `bp_pre_walks`), and that `--search-unproved` exists. Also the cap and nearest-fact functions (`most_held`, `bounding_nearest`), and that `--bounds-trace` rows come only from the final walk.
3. **Checks:** the 75 s package traces were useful. My first deletion experiments were wasted, because deleting lines shifted the traced line 480. The first diagnostic build was wasted on a `\"` inside an f-string hole. The touched tests, pre-push and clippy were all needed.
4. **One change that would have saved most:** for bounds-rule work, builder.md should say: "run `check --bounds --search-unproved` beside the plain run; if they differ, the book is stale, not the walk."
5. **What the issue lacked:**
   - `wrong I7`: the suspected `rules_at_call` batch was not the cause; the pairwise alike facts flooded the fact cap.
   - `broke I5`: the issue had no small probe, and the package trace's goal list misleads.
   - `knowledge: Probes | the "lost rule" rows list every open goal of the statement, not the rule's own question.`
6. **Traps the next builder will meet:**
   - Fact: Probes | `--bounds-trace N` names line N of the file as it stands, so blank lines out in a reduction instead of deleting them, or the trace prints nothing.
   - Fact: Probes | a bounds result that differs between `check --bounds` and `check --bounds --search-unproved` comes from a stale `nikaia.proofs` (ADR-270 D19 adopts the book-alone walk), not from the walk.
   - Fact: Lowering and lower-std | inside an f-string hole a string takes plain quotes (`{xs.join(", ")}`); `\"` stops lower-std.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | the fact cap is `most_held()` = 256, applied oldest-first in `bounding_hold`; questions take the 32/48 nearest facts (`bounding_nearest`, bounds_walk.nika); the trace's "N evicted by the cap" shows the flood.
   - Fact: Ledger and bounds proofs | `NIKAIA_FRESH_WALKS=1 nikaia check --bounds --search-unproved --bounds-trace 480 src/sv_sat.nika` in packages/logic takes about 75 s (2026-12-21, 4d382dc0).
   - Fact: Ledger and bounds proofs | at sv_sat.nika:235, held facts fell from 1315 (1060 evicted) to 198 (0 evicted) after 4d382dc0 (2026-12-21).
