1. **Time:** waiting on the main session's resolve-and-build (about 5 min), then my own `cargo build` check (5 min 05 s). Turns went mostly on finding who owned the cherry-pick.
2. **Lookups:** that the lane's checkout is also where the main session works, and how to tell whose merge or cherry-pick is in progress (`git status`, then the process tree). `qa-input.txt` held only the build errors, not the checkout's state.
3. **Checks:** the marker grep on HEAD and one fast-profile build. Neither was wasted, though the driver's rerun will repeat the build. I ran none of the other short checks.
4. **Change:** have the driver refuse to start short checks, or QA, while `.git/CHERRY_PICK_HEAD` or `.git/MERGE_HEAD` exists or the tree has `UU` files, and recheck after they finish.
5. **Missing from the brief:**
   - `rules-gap`: the input did not say that a cherry-pick was in progress when the checks ran.
   - `knowledge: Core | A short check that fails on conflict markers may have read another session's unfinished cherry-pick, so compare .git/CHERRY_PICK_HEAD's mtime with suite.log's before blaming a commit.`
6. **Trap:**
   - `Fact: Core | The driver's short checks read the shared checkout, so a cherry-pick or merge by the main session turns them red with no commit at fault: check git status first and leave the UU files alone.`
7. `Fact: none`
