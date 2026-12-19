1. **Cost:** very little; the run took about 10 turns. The one detour came from my own report: its `Body:` repeated "Fixes #3334" as prose, and I only caught it when I read the dry-run's commit message. I reworded it and dry-ran again.
2. **Looked up:** which commit had fixed the probe (one `git log | grep shared`), and a saved binary from before that fix (a loop over `target/bins/*` using `git merge-base --is-ancestor`). The brief could have named the binary, or a rule for picking one.
3. **Checks run:** the probe on HEAD, its typed variant, the new test with `--both-settings`, the same test on the pre-fix binary, `pre-push`, and the commit dry-run. None was wasted. No build or `lower-std` was needed, since nothing outside tests changed.
4. **Brief change:** for the "already fixed" path, tell the builder to pick the fails-before binary as the newest `target/bins/<sha>` that is an ancestor of the fixing commit, and give the one-line command for it.
5. **What the issue lacked:**
   - `wrong I7`: the check meant to settle the cause (typed `Shared(n)` draws NK1102) is out of date. On develop that shape is copied out and prints `true`.
   - `rules-gap`: the issue was filed while #3334, a sibling issue about the same `Shared` hull, was open and later fixed. Nothing asks an issue to name an open issue on the same defect, so this one could not point at it.
6. Facts for the next builder:
   - Fact: Core | A commit message's prose must not say "Fixes #N" for another issue, even one already closed; write "the fix for #N", and read the dry-run's message before committing.
   - Fact: Probes | To get a binary from before a fix, take a `target/bins/<sha>` for which `git merge-base --is-ancestor <sha> <fix>` holds; run the test there with `nikaia test --project tests/compiler --filter NAME`.
7. Fact: none
