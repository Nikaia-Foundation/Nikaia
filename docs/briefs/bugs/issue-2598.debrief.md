1. **Most time:** waiting on the build cycle and the two pre-push runs. The first pre-push turned red on an expectation that pinned the old help (`a_tuple_a_lending_walk_hands_is_only_borrowed.stderr`), so I had to run it a second time. `--bless` did not create the `.stderr` for the new test, which cost two more turns.
2. **Looked up:** where the help text lives (`a_part_of_a_loan_handed_over` in `check_values.nika`, called from `hands_over_path_of` in `check_takes.nika`), and that `a_copy_said` already writes `?.clone()`. One grep found both; the brief could have named the function.
3. **Checks run:** the issue's probe, the accepted form, the cycle (old `lower-std`, build, new `lower-std`), the new test on both binaries, pre-push twice, and the rebuild for the fixpoint. Wasted: the `--bless` attempt and one `sleep 1` no-op.
4. **Change that saves most:** builder.md should tell a run that rewords a help to grep `tests/compiler/tests/*.stderr` for the old text before the first pre-push. That would have saved the second ten-minute expectations run.
5. **What the issue lacked:**
   - `wrong I7`: "the NK2106 help text in the checker's ownership pass" was close but vague. The help is in `check_values.nika` `a_part_of_a_loan_handed_over`, which had no access to the type.
   - `knowledge: Core | \`nikaia test --bless\` does not create a missing .stderr for a new refusal test; write it from \`nikaia check F.nika 2> F.stderr\` run in tests/compiler.`
6. Facts for the next builder:
   - `Fact: Core | nikaia test --bless does not write a new test's missing .stderr; capture it with \`nikaia check tests/NAME.nika 2> tests/NAME.stderr\` from tests/compiler.`
   - `Fact: Lowering and lower-std | A reworded NK help can turn existing .stderr expectations red; grep tests/compiler/tests/*.stderr for the old help text before the first pre-push.`
7. `Fact: none`
