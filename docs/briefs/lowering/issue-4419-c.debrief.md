1. **What cost the most:** tracing the inexactness. The `NIKAIA_ASK_LOG` byte gate pulled in other functions' bodies at the same byte, so the logs interleaved. Each on/off pair of package runs took about 4 minutes cold. The two `lower-std` cycles to try the draft and the one to restore the tree also cost time.
2. **What I had to look up:** where `BoundsMark`, `bounding_past_loop` and `bounding_past_whole` sit in `bounds_walk.nika`. Also that the book (`nikaia.proofs`) keys on fresh names, so any change in walk order turns its hits into misses.
3. **Checks run:** the standalone `sv_array_scan` probe, package runs with and without the book, and fresh-name-normalized question diffs; the restore cycle plus one cold `lower-std`. Wasted: the run with HEAD's book. Its result (+25 % loop-body walks) measured book misses, not resume.
4. **One change that would have saved the most:** have the brief put a cost ceiling first. Count the loop-body walks inside rewalk segments before the first skip, before building anything. That upper bound (about 2.5 %) would have ended the run in a few turns.
5. **What the issue lacked:**
   - `wrong I7`: it assumes the tail rewalk is most of the cost; with the book removed, resume saves 2.5 %.
   - `broke I5`: "drop by a third" is not backed by a measured upper bound.
   - `knowledge: Ledger and bounds proofs | an A/B walk-order probe must run with nikaia.proofs deleted, or book misses swamp the figure`.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | bounding_mark/bounding_back restore only facts.facts/ints and walk state, not entry-value (x@pos) facts, so a snapshot taken mid-trial is not exact.`
   - `Fact: Ledger and bounds proofs | after a bounds_walk change is reverted, even a cold lower-std (NIKAIA_NO_CACHE=1, fresh XDG_CACHE_HOME) left nikaia.proofs +15/-28 off HEAD dbd1bb9a7 (2026-12-20).`
7. **What the next builder in this area needs first:**
   - `Fact: Ledger and bounds proofs | measure: in a git-archive copy of packages/logic with nikaia.proofs deleted, NIKAIA_BOUNDS_COUNT=1 NIKAIA_NO_CACHE=1 nikaia check --bounds src/sv_simplex.nika; loop.body 43264, walk.ask 780674 (no-resume path of the uncommitted draft, which is HEAD's walk; 2026-12-20, HEAD dbd1bb9a7).`
   - `Fact: Ledger and bounds proofs | the #4419 resume draft (wip/4419-resume 046185a1e) gives loop.body 42189 on the same run, -2.5 %; its first inexact question is in sv_lattice at byte 10019 (2026-12-20).`
