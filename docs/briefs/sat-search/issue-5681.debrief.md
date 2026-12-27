1. **Most time:** waiting, not turns: two cold `lower-std` cycles (about 10 and 5 minutes) and pre-push (over 10 minutes). Next came reading `BoundsBeside` and `walk_view.nika` for the two-file form, which I then left out.
2. **Looked up:** ADR-369 D4 (the flow follows the arguments of calls), `rules_demanded` as the place, the `.bounds` format, and what `x.y` of `WALK_VERSION` means for kept walks.
3. **Checks:** probes, `lower-std` with fixpoint, `unproved --check`, `test --known`, 550 filtered tests, clippy, fmt, old/new walk counts, pre-push. Wasted: workgate on the filtered run (falsely red), the first clippy run (`head` cut off its result), the first probe matrix (stale kept walks), and part of the 550 tests, since pre-push runs the `prover_`/`solver_`/`bounds_` tests itself.
4. **One change:** `builder.md` should say that after a `y` step a probe already run on the old binary must have its text changed before it is run on the new one.
5. **The issue:**
   - `rules-gap`: it did not say that #5527 is the same defect and is finished by the same commit.
   - `knowledge: Ledger and bounds proofs | ADR-369 D4 (amended 2026-12-17) decides which reads propose a found rule, and rules_demanded in bounds_rules.nika implements it.`
6. **Traps:**
   - Fact: Core | `check --bounds` answers from a kept walk keyed by the `x` of `WALK_VERSION`, so after a `y` step an unchanged probe still shows the old binary's `checked`; change its text, e.g. a comment line.
   - Fact: Core | A commit may change a `.nika` without its lowered output (a2f43ab99b, `sv_sat.nika`), so your `lower-std` can write lowered hunks that are not from your change; compare with `git log` before explaining them.
7. **Same work area:**
   - Fact: Ledger and bounds proofs | Found rules are proposed in `rules_candidates` and filtered by `rules_demanded` (`bounds_rules.nika`), which matches fields by name across all types of a file, so a test needs its own field names per shape.
   - Fact: Ledger and bounds proofs | `rules_demanded` sees one file only; `BoundsBeside` (`bounds_frame.nika`) carries no reads of other files, so a callee in another file stays checked (2026-12-27, d7fb79dd).
   - Fact: Ledger and bounds proofs | To measure prover work, set `NIKAIA_WORK_LOG=FILE`, run `check --bounds` on fresh-text copies with the old and new binary, and sum walks and asks: 75 programs gave 4162/4162 walks and 10770/10760 asks (2026-12-27, a2f43ab99b against d7fb79dd).
   - Fact: Ledger and bounds proofs | `workgate.nika` on a filtered `nikaia test` log is falsely red on `main.nika`, because it sums many programs and repeated processes under one name (2026-12-27).
