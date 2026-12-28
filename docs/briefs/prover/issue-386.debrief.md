1. **What cost the most:** the `sv_sat` proof regression. The second `lower-std` changed lowered `logic`, and two 4-minute `--bounds-trace` runs of the whole file (old and new binary) were needed to see that a loop's entry facts were gone. The cause was meeting type ranges inside every `bounding_range` call; I narrowed it to the u64 rule only. Two more build cycles followed: the fix, then the `WALK_VERSION` raise that pre-push asked for after the fact.
2. **What I looked up:**
   - That item 2 (`/ k`, `% k`) was already built by #1631 and #3369.
   - How own numbers (`bounding_defined`, `walk.defining`) work.
   - Where `bounding_fits_asked` falls back to ranges.
   - The `WALK_VERSION` rule in `bounds_proven.nika`.
   The brief could have named all four.
3. **Checks run:** the probe matrix, the package type check, three build cycles, `check --bounds` on all 306 `.bounds` tests old vs new (about 3.5 min, the decisive one), blessing the 3 new tests, the new tests on the old binary, `ledgers --check` on new and old, pre-push twice. Wasted: the first pre-push, which flagged the version only after the full cycle.
4. **One change:** builder.md should say that a change to a `bounds_*.nika` walk file needs a `WALK_VERSION` raise in the same edit, before the cycle.
5. **What the issue lacked:**
   - `wrong I4`: item 2 (`/ k`, `% k` through a fresh variable) was already built by #1631 and #3369.
   - `knowledge: Ledger and bounds proofs | a range rule added inside bounding_range changes loop-head facts everywhere; put a new interval rule in the fallback that needs it`.
   - `rules-gap`: the issue did not name `packages/logic` `sv_sat` as the place where proofs regress.
6. Traps the next builder will meet:
   - Fact: Ledger and bounds proofs | A change to a walk file needs a `WALK_VERSION` raise in `bounds_proven.nika` (x if the walk may prove less, y if it only proves more), or pre-push is red.
   - Fact: Ledger and bounds proofs | If the second `lower-std` changes `lowered/logic/*`, the walk lost or gained proofs in `packages/logic`; diff `check --bounds packages/logic/src/sv_sat.nika` old vs new (about 4 min each, run in parallel).
7. For the next builder in this area:
   - Fact: Ledger and bounds proofs | To compare proofs, run `check --bounds` on each `tests/compiler/tests/*.bounds` program from `tests/compiler` with the old and new binary and diff (306 files, about 3.5 min, 2026-12-20, 5e75e431).
   - Fact: Ledger and bounds proofs | `packages/logic` ledger was already stale before this change (`ledgers --check`, 2026-12-20, old binary 332dbcb4fdf8).
