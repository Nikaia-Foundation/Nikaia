1. **Most time:** finding which commit fixed it. 571 commits lay between the filing compiler build and the oldest saved one, and my first guess (`f971ec589`) was wrong. Searching commit subjects for `push|insert|list literal` turned up `e6d8f72be` in about 3 turns. Running the tests took the most wall time (about 3 runs of 1–5 minutes).
2. **Looked up:** nothing in ADRs or the language. I only had to check which saved builds exist (`target/bins/`) and whether the filing build was an ancestor of the fix.
3. **Checks:** the test with `--both-settings` on HEAD was needed. The runs on `e05ece0f8` and `ae13bf06b` added little: both passed, so they narrowed nothing. I did not rebuild the unfixed compiler to confirm the fix by experiment. The commit message names the exact shape (`let mut names = ["x"]`, a push of owned text), so I judged it traced.
4. **Brief change:** for an issue saying "test X is red on develop", tell the builder to run `git log <filing-sha>..HEAD --grep` on the issue's NK code and shape, and to check whether a sibling `Fixes #N` landed just after the filing build.
5. **Issue judged by docs/issues.md:**
   - `wrong I7`: the suspected `text_tiers.nika` push/insert demotion was not the cause; it was `check_core_call_on_own_kept_as_a_view` (#2990), fixed under #3294.
   - `rules-gap`: when the driver files a Found about a red test, it does not check whether another builder's report from the same batch already fixed it. #3294's fix came an hour later.
6. Fact: Probes | An issue filed by the driver about a "red on develop" test is often fixed by a sibling issue in the same batch: run the test first, then search the subjects of commits after the filing build for its NK code and shape before reading code.
7. Fact: none
