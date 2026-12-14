1. **What cost the most:** waiting. The `lower-std`/build/`lower-std` cycle, the `it` tests and `pre-push` with expectations each took a background round. Finding the code was quick. One thing slowed me down: after the cycle I couldn't tell whether the second `lower-std` had changed a lowered file, so I hashed `git diff` and ran `lower-std` a third time.
2. **What I had to look up:**
   - The NK1137 row in Part III, which already lists "at a `return`".
   - That `the_caller_writes_no_reference` is called from `check_core_returns`, but only when the value is a view of the subject.
   - That `expect_type` in `check_expect.nika` is where the help gets `from a` added to it.
   - That about 15 Rust `it` tests still write `return ref` (they check tethers and lowered text, not findings).
3. **Checks:** probes of 9 shapes on `$NIKAIA_OLD`, one build cycle, the two new tests (blessed, then run in both settings, then run on the old binary), 6 `it` modules (165 passed) and `pre-push` (expectations green). One run was wasted: my first `it` grep matched `test result_source::` lines and cut off the summary, so I ran it again. Blessing with `--bless` instead of `--bless-stderr` also cost a turn.
4. **Change that would save the most:** the cycle line in builder.md should print whether the second `lower-std` changed anything (an md5 of `git diff lowered/` before and after). As written, its `git status` can't tell the fixpoint apart from the first lowering.
5. **What the issue lacked:**
   - `broke I7`: the cause was not marked and named only `way_out_of_a_mismatch`; the NK1343 side lives in `check_core_returns` and `check_function_tail_checks`.
   - `rules-gap`: the issue's text was older than the comment that decided it. Its "Found" still asked for a wording decision, and only the 2026-12-06 comment held the real Done-when.
   - `knowledge: Checker and views | a last value `ref s` takes a separate path (check_function_tail_checks) from `return ref s` (check_core_returns); a refusal at a way out needs both.`
6. **Traps:**
   - `Fact: Core | a refused test program is blessed with `nikaia test --filter NAME --bless-stderr`; plain `--bless` leaves it red with "no .stderr expects it".`
   - `Fact: Checker and views | many Rust it tests still write `return ref x` without checking its findings, so a new NK1137 there turns nothing red; check the findings-based tests (borrowed_subject) explicitly.`
7. **Work area:**
   - `Fact: Checker and views | way-out refusals: check_core_returns (check_core_leaves.nika), check_function_tail_checks (check_function.nika), help text for `returns` mismatches in expect_type (check_expect.nika); `pre-push -- --only expectations` ran 858 tests green (2026-12-13, 60ec0cfc).`
