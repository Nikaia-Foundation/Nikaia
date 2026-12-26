1. **Most cost:** almost nothing. The one wasted call was `nikaia test --bless`, which wrote no `.stderr` for a refusal test. A second turn went to finding a binary built before the fix, so I could show the test failing there.
2. **Looked up:** the issue's probe says "same `use`/`struct Res`/`impl Cleanup` lines as above", but those lines aren't in the issue. I rebuilt them from #3048's test. The fixing commit (2b2bffe26, under #3048) took one `git log --grep`.
3. **Checks run:**
   - The probe on HEAD.
   - The probe on the pre-fix binary `target/bins/94719a296862`.
   - The test with `--both-settings` on the new build, plus `$NIKAIA_OLD`.
   - `pre-push`.

   The only wasted one was `--bless` without `-stderr`. I skipped the build, `lower-std` and clippy, since nothing in the compiler changed.
4. **One change:** when the driver files a `Found:`, it could note the issues and commits that landed after the run that wrote it (here #3048 / 2b2bffe26, a day later). The builder would then know at once that the probe probably passes already.
5. **What the issue lacked:**
   - `broke I5`: the probe says "same lines as above" instead of being copied whole, so it doesn't stand alone (#1726, #1824).
   - `knowledge: Core | the driver's target/bins/<sha>/ holds binaries from before recent fixes; git merge-base --is-ancestor FIX <sha> picks one for the fails-before run without a build.`
6. **Traps for the next builder:**
   - `Fact: Core | A refusal test's .stderr is written with nikaia test --bless-stderr; plain --bless writes only .stdout and leaves the refusal test red.`
   - `Fact: Probes | A fails-before run for an already-fixed issue uses a target/bins/<sha>/nikaia older than the fix (pick it with git merge-base --is-ancestor), so no build is needed.`
7. **Work area:** no topic section was named, and I worked in none. `Fact: none`
