1. **Cost**: the cycles and long checks. Each `lower-std` took 3-8 minutes, the cold `packages/logic` comparisons 28 minutes over two pairs, and `ledgers.nika -- --refresh` 9 minutes. A few turns went on the proof cache: the second run took 0.8 s and looked fixed.
2. **Looked up**: ADR-prover-graph-v1 D5a-D8, ADR-prover-loops-v1 D19 (`WALK_VERSION`), `bounding_known_of` and its precedent `unnamed` (#3285), the `NIKAIA_BOUNDS_COUNT` counters, and the stale-book rule.
3. **Checks**: the new test on both binaries, seven `nikaia test` filters, clippy, fmt, pre-push, the `lower-std` fixpoint, and old/new `check --bounds`. Wasted: the first `packages/logic` comparison (stale book), one count job that waited on it until it was killed, and the first clippy run, whose result my `head` cut off. The `bounds` and `prover` filters partly repeated pre-push's `area-tests`.
4. **One change**: have the brief name *Ledger and bounds proofs* under `Facts:` for a slow `check`, with the rule "measure with an empty `NIKAIA_CACHE_DIR`, and compare walks without the package's book".
5. **Issue**:
   - `broke I5`: the probe did not say it needs an empty proof cache.
   - `wrong I7`: the suspected search was not the cause; `bounding_known_of` gave every question every call result.
   - `knowledge: Ledger and bounds proofs | NIKAIA_BOUNDS_COUNT=1 prints one nikaia-count line per walk.ask and book.search, which separates more questions from slower ones.`
6. **Traps**:
   - Fact: Probes | A slow `check` fills `~/.cache/nikaia/proofs`, so time each run with `NIKAIA_CACHE_DIR` on a new empty directory; `NIKAIA_NO_CACHE=1` asked fewer questions (2,827 against 16,465) and hid the slowdown of #4576 (cause not traced).
   - Fact: Ledger and bounds proofs | After a walk change, a package's committed `nikaia.proofs` answers the old questions only, so compare old and new binaries on a copy without that file.
7. **Next builder**:
   - Fact: Ledger and bounds proofs | `bounding_known_of` in `bounds_walk.nika` picks a question's facts; an axiom that names a new number per walk goes through `bounding_apart_axiom` or `bounding_ensuring_axiom`, never straight into `walk.axioms`.
   - Fact: Ledger and bounds proofs | `check --bounds --bounds-trace asks FILE` lists each question's facts; the most `result#N` in one question fell from 66 to 2 for `max` (2026-12-24, d40334ab).
   - Fact: Ledger and bounds proofs | `check --bounds` of `packages/logic` with no book and an empty cache: 8 min 11 s at f00f908366, 7 min 36 s with the fix later committed as d40334ab, both 1827 of 3599 indexes and 1074 of 2031 operations (2026-12-24, wall time, one run each).
