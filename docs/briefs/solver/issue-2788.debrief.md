1. **Most cost:** very little. About 8 turns: reading the brief, finding that #3425's commit had already built the decision, reading its two tests, and running them. The two `nikaia test` runs took the most wall time.
2. **Looked up:** whether the #3425 commit had added a test with the issue's `swap_last` probe, and the format of a done-without-commit report (I took it from issue-2777-retry's report). The brief could have said that the 2026-12-12 comments moved this issue's work into #3425's commit.
3. **Checks:** `git log --grep` for #2788 and #3425 was the useful one. The two filtered `nikaia test` runs confirmed the result on HEAD. Nothing was wasted. I skipped the build, `lower-std` and pre-push because nothing changed.
4. **One change:** the driver should not queue an issue whose last comment says another issue's fix built it ("superseded by variant (a), built under #3425"). It should send it to the supervisor to close by hand.
5. **Issue judgment:** `broke I13`: after the decision moved to (a) and #3425 closed, nobody rewrote the *To build* or *Done when*, so they still described decision (b).
   `knowledge: Core | an issue whose work another issue's commit finished has no commit left to carry its Fixes #N, and the report asks for a manual close through Comment:`.
6. Fact: Core | Before planning, read the issue's last comments: "superseded" or "built under #N" means run the tests that commit added and report done with no commit.
7. Fact: none
