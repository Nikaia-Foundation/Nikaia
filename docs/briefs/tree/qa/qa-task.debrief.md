1. **Cost:** nothing large. The run was short and cheap (under $0.20); most of it was reading the input and running the red tests again.
2. **Lookups:** that the fix `5212dd7b46` was already on HEAD, committed after the red merge `c82e46b3c6`. `git log` showed it, and the input could have said so.
3. **Checks:** the build (a no-op), the six red programs one by one and `type_rules::` were all needed. The `ps` look was only to see whether another run was using the checkout.
4. **One change:** the driver should name HEAD in `qa-input.txt`, list the commits made since the red one, and re-run the red steps before it starts QA.
5. **The brief lacked:**
   - `rules-gap`: the input did not say that HEAD had moved past the checked commit `c82e46b3c6`.
6. **Traps:**
   - `Fact: Scripts | A QA input can describe a commit older than HEAD, so run git log <checked sha>..HEAD before reading the failures, since the fix may already be committed.`
7. **Work area:**
   - `Fact: none`
