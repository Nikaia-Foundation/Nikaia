1. **Most turns:** the holder side, not the hand-on. Once `closed_by_hand` dropped the NK2605 at `r`, lists that hold failing-cleanup values went silently accepted. To fix that I had to trace the `let` path (`check_core_stmt` let handling, then `check_crossings_a_value_with_a_cleanup_bound`). I also had to find that `let mut all = Vec()` has an open type at the `let` and needs a second check at the block's end.
2. **Looked up:** ADR-297 D1/D2 (cleanup follows the value, dies with its owner). Also where held refusals settle: `failing_cleanups_settled`, `failing_cleanups_said` and `closed_by_hand` in `check_takes.nika`, and `CheckPendingCleanup` in `check_state.nika`.
3. **Checks run:** a probe matrix of about 15 shapes on old and new binaries, `lower-std` plus fixpoint, both new tests on `$NIKAIA_OLD` (failed) and `--both-settings` (pass), `--filter cleanup --both-settings` (19 ok), pre-push, commit dry run. None wasted, though bless not creating a missing `.stderr` cost a round.
4. **Change that would have saved most:** the brief should say that `nikaia test --bless` writes no `.stderr` that does not exist yet (touch it first), and that lowering adds `nikaia.proofs` lines that go into the commit.
5. **What the issue lacked:**
   - `rules-gap`: it named only the false refusal. It did not say that the holder (a list with a written or open type) was falsely *accepted* before the fix, which makes the fix two-sided.
   - `knowledge: Lowering | a let with a written type checks the literal's inferred type for cleanups unless check_core_stmt passes written_ty`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr/.stdout; touch the file first, then bless.`
   - `Fact: Lowering | lower-std appends proof lines to crates/nikaia-std/src/compiler/nikaia.proofs for changed functions; that file belongs in the commit.`
   - `Fact: Core | pre-push adr-refs is red on develop (2026-12-06, d0bebb60d): view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika cite ADR-views-v4 D37, which does not exist.`
7. **Work area:**
   - `Fact: Cleanups | held NK2605/pausing refusals live in check_takes.nika (closed_by_hand, a_held_cleanup_returned); open let holders are re-asked at block end by check_crossings_open_holders_typed (2026-12-06, 2b2bffe2).`
