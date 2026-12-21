1. **What cost the most:** almost nothing. The prompt listed #4403 as open, but `git log` found its fix commit in HEAD. It took one more call to see that the commit sits only on `origin/queue/wasm` and not on `origin/develop`, so the issue is not closed yet.
2. **What I had to look up:** only where the fix for the dependency had landed. The brief could have said "#4403's fix is queued on `queue/wasm`, not on `develop`".
3. **Checks:** I read the brief, ran `git log --grep 4403`, read the fix commit's message, ran `git branch -r --contains` and measured disk. None was wasted. I ran no probe because the open dependency ends the run first.
4. **One change:** the driver should not queue an issue while a `Needs #N` is still open. If it must, the state line could say "open, fix queued on `queue/<lane>`". That would make the blocked verdict immediate and stop a run from being spent on it.
5. **What the issue lacked:** `complete`. It names its dependency plainly (`Needs #4403`). The one gap is in the driver's queueing, not in the issue.
   - knowledge: Core | A dependency whose `Fixes #N` commit is in the local `develop` is still open until the red lane moves `queue/<lane>` onto `origin/develop`, so a run waiting on it stays blocked.
6. Fact: Core | `git branch -r --contains <sha>` shows whether a dependency's fix is only on `origin/queue/<lane>` (still open) or already on `origin/develop` (closed once pushed).
7. Fact: none (no topic section was named, and nothing was measured beyond disk: test cache 1.8G, 20G free, 2026-12-21, HEAD 99184ba8e).
