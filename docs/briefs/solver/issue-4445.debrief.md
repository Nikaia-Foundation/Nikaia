1. Almost nothing. The run took two tool calls: one read the brief and checked the dependency, one wrote the blocked report.
2. Nothing. The prompt already listed #4075 as open, and `git log --grep` settled whether its fix was on HEAD.
3. Checks run: `git log -400 --grep='Fixes #4075'` and a wider `--grep='#4075'`. The wider one was not needed for the verdict, but it showed that only `Part of` commits exist (ab7680eda "#4075 r4").
4. The driver should not queue an issue whose `Needs #N` is open with no `Fixes #N` on the lane's HEAD. This run cost only a little, but it cost something.
5. Issue: complete. Why, What and Done when are all there, and the dependency is named.
6. Fact: Core | An issue whose `Needs #N` is still open, with only `Part of #N` commits on HEAD (e.g. #4445 waiting on #4075, 2026-12-20), is blocked at the first turn; `git log -400 --grep='Fixes #N'` settles it.
7. Fact: none
