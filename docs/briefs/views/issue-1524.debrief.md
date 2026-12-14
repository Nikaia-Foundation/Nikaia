1. **Most time:** waiting on the one lower-std, build and lower-std cycle, then on the test filters and pre-push. I spent few turns. Finding the cause took about 6 reads, because the issue already named the function.
2. **What I looked up:** that `self.p` alone is accepted through `hands_back_a_view_of_the_subject` (check_boundary.nika). I also traced where NK1131 for an arm comes from: `check_core_lent_places_in_arms_handed_back`, which is skipped when `tail_view` is true. The issue could have named both.
3. **Checks run:** the probe on the old binary (needed), the new test before and after the fix, and five `--both-settings` filters (arms_, view_of, lent, choice, handed; 412 passed). The `from_self` filter matched no test, so it was wasted. I also ran pre-push with the expectations step (858 tests). The build after the cycle was a no-op: the second lower-std had changed nothing.
4. **One change to builder.md:** say how to tell whether the cycle's second lower-std changed a lowered file. Its `git status` line lists the files the first pass changed too, so it doesn't answer that. Diffing against a snapshot taken after the first pass would.
5. **What the issue lacked:**
   - `broke I7`: the Found named `lent_arms_handed_back` without marking it traced or suspected (it turned out right).
   - `broke I5`: its `Needs:` (how a view type prints) was not a real dependency, and the supervisor's comment had to set it aside.
   - `rules-gap`: the snippet had no `struct` definitions or `main`, so I had to write the probe myself.
6. **Traps:**
   - `Fact: Core | The cycle's closing git status lists every lowered file changed since HEAD, not what the second lower-std changed; one more cargo build (0.1 s when nothing changed) settles the fixpoint.`
   - `Fact: Probes | A view-result probe for a non-text type needs a struct field of a struct type (U { k: String }); a text field takes the separate text path in lent_arms_handed_back and hides the defect.`
7. **Work area:**
   - `Fact: Views | A choice handed back as a view is judged in lent_arms_handed_back (check_arm_leaves.nika), called from the tail in check_function.nika and from return in check_core_leaves.nika; when it returns true, NK1131 for the arms is skipped (2026-12-13, 2468e7fa).`
