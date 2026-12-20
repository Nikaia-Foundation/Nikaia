1. **Most turns:** few were spent. The one extra step was finding out why `git log --grep` turned up `Fixes #4249` while the prompt lists #4249 as open. `git branch -r --contains` answered it: the fix is only on `queue/bv`, not yet on `origin/develop`.
2. **Looked up:** nothing. The brief and the prompt held the state of #4249 and the rule that an open dependency blocks.
3. **Checks:** I read the brief and ran `git log -400 --grep=4249` and `git branch -r --contains`. None were wasted, though the branch check only made the report more precise; the prompt's state line was enough to decide. I ran no probe because no bit-vector code for this issue exists to probe.
4. **One change:** the driver should not queue an issue whose `Needs #N` is still open. If it has to, it should say in the prompt that the dependency's fix is waiting on `queue/<lane>`, so the builder doesn't stop to wonder about it.
5. **What the issue lacked:** `complete`. It names #4249 under "Needs", the files and the ADR decisions. Being started while #4249 was open is the driver's fault, not the issue's.
6. Fact: Core | A `Fixes #N` commit found by `git log` in the shared checkout may be on `queue/<lane>` only, not yet on `origin/develop`. Then #N is still open, and the prompt's state line decides (check with `git branch -r --contains SHA`).
7. Fact: none (I built nothing in the solver area, so I have no figures).
