1. **Cost:** little. Nearly all the time went on one `cargo test --test it -- range_spelling::` build and run; the diagnosis took about three calls.
2. **Lookups:** whether the fixing commit `3e836cd8cd` was an ancestor of the checked commit `c68ccb7c` or only of HEAD. The input could have said that HEAD had moved since the check.
3. **Checks:** only the `range_spelling::` tests (6 passed), and none was wasted. I ran no clippy or pre-push, since nothing changed.
4. **One change:** the driver should compare the checked commit with HEAD before starting QA, and re-run the red test or list the later commits that touch the failing file.
5. **Issue (here `qa-input.txt`):**
   - `rules-gap`: it did not say that HEAD already held `3e836cd8cd`, which fixes its only red step.
   - `rules-gap`: its step lines named only `cargo test --test it`; the failing test and line were further down, in the log tail.
6. `Fact: Core | Before fixing a red check, run git log CHECKED..HEAD on the failing file, because the checked commit can be older than HEAD and the fix may already be there.`
7. `Fact: none`
