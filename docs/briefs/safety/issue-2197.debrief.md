1. **Most cost:** waiting on the build cycle. I also wasted one tool call waiting with a `tail --pid` loop, which was pointless. Staging for `pre-push` cost an extra turn, because `git add -A` refuses a path already removed with `git rm` or never tracked.
2. **Looked up:** where an unknown `std` member gets refused (NK1171 in `a_member_is_refused`, `check_members.nika`). I also searched for an "error corpus where codes are listed" and found none: `docs/error-corpus.md` covers only parse errors, and the code table in Part III already listed NK1314. Both could have been in the issue.
3. **Checks:** the probe on HEAD and after the build, the fixpoint build, the three touched tests with `--both-settings`, the fails-before run on the old binary, `cargo fmt`, `clippy`, the `nikaia-std` `process::` unit test and `pre-push`. Wasted: the wait loop. The fails-before run says little, because the old binary fails with an internal error (NK1343) against the re-lowered std, not with the refusal.
4. **Change:** builder.md could say that files already `git rm`'d have to be staged with `git add -u` or left out of `git add`. Better still, `pre-push` could take the report's `Files:` itself.
5. **Issue:**
   - `knowledge: Core | an absent std member is refused in check_members.nika a_member_is_refused (NK1171), the place for a removed-function refusal.`
   - `wrong I5: "add NK1314 to the error corpus where codes are listed": the code table in 30-nikaia-tooling.md already had it, and docs/error-corpus.md covers parse errors only.`
   - `rules-gap: the issue did not name the second caller of is_word, tests/compiler/tests/raw_sink_predicates.nika, which had to change too.`
6. **Traps:**
   - `Fact: Core | git add -A of a path already git rm'd fails with "pathspec did not match"; stage deletions with git add -u, or leave them out.`
   - `Fact: Tests and the gate | after a change to std's runtime .nika, the old binary fails a test with NK1343 against the re-lowered std, so a fails-before run shows only "fails", not which refusal.`
