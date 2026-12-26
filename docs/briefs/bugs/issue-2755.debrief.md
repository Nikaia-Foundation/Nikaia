1. **Most cost:** a few turns spent finding the commit that fixed it and a binary from before that fix. The run itself was short, since the probe already passed on develop.
2. **Looked up:** which binary in `target/bins/` comes from before the fix (`git merge-base --is-ancestor` on each sha), and which existing test already covered the shape (`a_lent_tuple_of_copies_is_kept_by_value`). The brief could have given me the subject of the fixing commit, which landed under #2754.
3. **Checks run:**
   - The probe on HEAD.
   - The new test on the before-fix binary (fails with NK1343) and on HEAD.
   - `nikaia test --both-settings --filter`.
   - `pre-push` and the commit dry run.
   - Wasted: `scripts/probe.nika --file` on a scratchpad path, which it refuses.
4. **One change:** when the driver files a Found from a run, it could check whether a later commit's message names the same shape (here #2754's commits, the same day) and name it in the issue. The builder would then start at the pin step.
5. **What the issue lacked:**
   - `rules-gap`: it did not name the sibling issue #2754 (lent tuple pushed or kept), which was being fixed in parallel and covered this probe.
   - `knowledge: Probes | scripts/probe.nika --file accepts only a path below the working directory; a scratchpad probe runs with plain target/fast/nikaia run.`
6. **Facts:**
   - Fact: Core | The stored before-binaries in `target/bins/<sha>/` give a fails-before run for a fix already on develop: choose one whose sha does not contain the fix (`git merge-base --is-ancestor FIX SHA` fails).
   - Fact: Probes | `scripts/probe.nika --file F` refuses F outside the working directory; run `target/fast/nikaia run F` from the scratchpad instead.
7. Fact: none
