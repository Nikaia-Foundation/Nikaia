1. **Most cost:** almost nothing. It took four tool calls. The only real question was a `Fixes #4434` commit that `git log` turned up. It looked as if #4434 might already be fixed, so I checked which remote branches hold that commit.
2. **Looked up:** nothing in the ADRs, the language or file locations. I only checked where the #4434 fix sits: it is on `origin/queue/sat-search` and not on `develop`.
3. **Checks:** I read the brief, ran `git log -400 --grep='Fixes #4434'` and `git branch -r --contains` on the commit it found. None were wasted. The prompt's state line ("#4434: open") was already enough to stop, and the `git log` grep, which the rules ask only for a `#N` the prompt doesn't list, was optional.
4. **One change:** the driver should not hand out an issue whose `After #N` is still open. Where the fix is already on a queue ref, the prompt's state line could say "open, fix on `queue/<lane>`, not yet on develop". Then the builder doesn't stop to wonder whether a `Fixes #N` commit found by `git log` means the dependency is met.
5. **Issue:** `complete`. The dependency is stated plainly ("After #4434"), and the driver's own comment says the issue waits for it.
6. Fact: Core | A `Fixes #N` commit that `git log` finds may sit only on `origin/queue/<lane>` (`git branch -r --contains SHA`), so it does not mean #N is closed: the prompt's state line decides, and an open dependency still blocks the run.
7. Fact: none
   I did no work in the solver area, so I measured nothing.
