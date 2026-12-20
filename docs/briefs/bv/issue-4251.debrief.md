1. **Most cost:** deciding whether #4249 counts as closed. The prompt marks it open, but its `Fixes #4249` commit is already in local HEAD (it sits in `origin/queue/bv`, not yet on `origin/develop`). Three `git` calls settled it. The run took about 6 turns.
2. **Looked up:** nothing beyond the brief. I checked by hand where the dependency's fix commit stands, and the prompt could have said so.
3. **Checks run:** `git log --grep='#4249'`, `git branch -r --contains`, `merge-base --is-ancestor`, and the disk figures. None was wasted. I ran no probe, because the run ends at an open dependency.
4. **Change that would save most:** the driver should not queue an issue whose `Needs #N` is open. If it does, *State of the issues* should say "fix in queue/<lane>, not on develop", so the builder can stop at once without investigating.
5. **What the issue lacked:**
   - `rules-gap`: no rule says whether a dependency whose fix sits in the same lane's queue (in the checkout, issue still open) counts as met. In this lane that blocks every chained step until the red lane integrates the queue.
   - `knowledge: Core | A dependency's Fixes commit can be in local HEAD and origin/queue/<lane> while the issue stays open until the red lane integrates the queue onto develop; the prompt's open state still decides.`
6. Fact: Core | Before reporting blocked on an open `Needs #N`, run `git branch -r --contains <fix sha>`: a fix only in `origin/queue/<lane>` keeps the issue open until it reaches `origin/develop`.
7. Fact: none (I worked in no area: blocked before reading `packages/logic`).
