1. **Most cost:** very little; one failing test, and most of the time went on reading the input, the note and the integrator's commits.
2. **Looked up:** that `origin/integrator/batchH` already held the fix (13b2fedaeb); the supervisor's note named the branch but predated the merged repair.
3. **Checks:** `--filter a_checked_conversion` (2 passed) was the one needed; the build was a no-op, and I did not run pre-push on the cherry-picked commit.
4. **Best change:** have a `supervisor-note.md` say which red run it applies to, or have the driver remove it once that run is over.
5. **QA input:**
   - `wrong I7`: not an issue but the same fault, in that the supervisor's note gave a work-gate red that this input no longer showed.
   - `rules-gap`: the input did not say that `1c659054e0` had taken the two proofs out on purpose.
6. Fact: Core | Before fixing a red test after an integrator merge, run `git fetch` and `git log HEAD..origin/integrator/batchH -- tests/compiler/tests/NAME.*`, since the follow-up is often already there (2026-12-24, 457e7f7b2e).
6. Fact: Prover | A change that takes a proof out of the bounds walk must search every test that runs `check --bounds`, including those that write their source inside the `.nika` and pin lines in `.stdout`, not just `.bounds` files (2026-12-24, 1c659054e0).
7. Fact: Ledger and bounds proofs | Since 1c659054e0 (2026-12-24, `WALK_VERSION` 35.0) the bounds walk no longer reads a checked conversion under `??` as its number for an index, while a claim still does (ADR-prover-stated-facts-v1 D3).
