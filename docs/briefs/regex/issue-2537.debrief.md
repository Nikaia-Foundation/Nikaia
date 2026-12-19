1. **Most cost:** almost nothing; it took 4 tool calls. The only real question was how to read a dependency that is still open while its `Fixes #906` commit already sits on `origin/queue/regex`. I followed the prompt's state, which says open.
2. **Looked up:** nothing beyond the brief. I ran `git log --grep='Fixes #906'` and `git branch -r --contains` to see where the fix was.
3. **Checks:** the dependency check and the git log grep were both needed. Nothing was wasted, and I ran no build, probe or test.
4. **Change that would save the most:** the driver should not queue an issue whose `After #N` points to an issue that is still open. That matters most when #N's fix sits on the lane's own queue, since this issue only becomes runnable once that fix lands on `develop`. Failing that, builder.md could say: "a dependency fixed only on `queue/<lane>` counts as open".
5. **What the issue lacked:** complete. The issue states its dependency (`After #906`), and the prompt gave #906's state.
6. `Fact: Core | A dependency whose "Fixes #N" commit is on origin/queue/<lane> but not on develop is still open; report blocked with "Needs: #N" and do not build on the queued fix.`
7. `Fact: none`
