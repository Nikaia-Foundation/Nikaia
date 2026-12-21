1. **Most cost:** the format detour. `nikaia fmt` rewrote about 700 lines of HEAD's `bounds_walk.nika`, so I had to restore the file and redo my edits. After that, the waits on the two build cycles and the 293-file bounds comparison.
2. **Looked up:** where `%` reaches the bounds walk (`bounding_combined`, the guarded `Rem` branch, #3693's comparison rule). Also `bounding_turn_steps` and `bounding_entry_value`, the `TermArena` method names (`equal`, not `eq`), and how a `.bounds` expectation is made (start an empty file, then `--bless`).
3. **Checks run:**
   - Useful: `--bounds-trace` on line 6, which found the real cause at once. The old-vs-new binary probes, the bounds report diff over all 293 `.bounds` tests, the fixpoint, clippy, pre-push and the new test.
   - Partly wasted: the 1m47 whole-package `check --bounds` on `logic_lia.nika`, run to find the drifted line 712. A `grep '+= 2'` found the site faster.
4. **One change:** builder.md should say "a bounds Found: run `check --bounds --bounds-trace LINE` on the probe first". The facts list for the goal shows which fact is missing in one call.
5. **What the issue lacked:**
   - wrong I7: it blamed a missing counter parity fact. The counter's parity was already known; the length's `% 2` fact was missing.
   - broke I5: "logic_lia.nika 712" names no function, and the line has drifted.
   - rules-gap: the supervisor's Done when ("the site is proved") did not check that the site has a precondition that could prove it. It does not; D11 leaves it checked.
6. Fact: Core | `nikaia fmt` rewrites about 700 lines of HEAD's `bounds_walk.nika` (re-indents multi-line `if` conditions), so edit that file without fmt or check `git diff --stat` after it.
   Fact: Ledger and bounds proofs | A new test's `.bounds` file is created empty, then `nikaia test --filter NAME --bless` fills it; `--bless` alone does not create it.
7. Fact: Ledger and bounds proofs | `bounds_walk.nika`: `bounding_combined` makes a term from an operator, and `bounding_while` builds the turn facts (`steps`, `turn_facts`). `bounding_loop_guesses` holds the guess candidates.
   Fact: Ledger and bounds proofs | To check that a prover change leaves other reports alone, run `check --bounds` with `$NIKAIA_OLD` and the new binary on each `tests/compiler/tests/*.nika` that has a `.bounds`, and diff. On 2026-12-15 at c88ec9b1, only the new test differed of 293 (the loop took about 10 minutes).
   Fact: Ledger and bounds proofs | `% c` by a constant used to give no term. Since c88ec9b1 it is `l - c*q`, and lower-std then proved new overflow checks in `sv_*.rs`, `hash.rs` and `time_spans.rs`.
