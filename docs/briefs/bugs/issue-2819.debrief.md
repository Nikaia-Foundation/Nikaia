1. **Most turns:** working out how to run a probe at `user-parallelism = yes`. I first looked for a manifest key in the test files, and only then saw that `nikaia run --user-parallelism yes|no` exists. After that the run was short: the probe already passed, so the job was only to pin it with a test.
2. **Looked up:** how to pick the setting (the `--user-parallelism` flag), what `--both-settings` covers, and that commit d759e3d08 (the fix for #2830) fixed the bug. The brief could have handed me the flag and a `git log` hint pointing at #2830.
3. **Checks:** the probe at yes and at no, the new test with `--both-settings` on `$NIKAIA_OLD`, `pre-push`, and the commit dry-run twice (my Body said "Fixes #2830" in prose, so I had to reword it). None were wasted. I could not show the test failing before the fix: no binary from before d759e3d08 was left in `target/bins`.
4. **Change that would save most:** when the driver files a Found, it should check it against issues closed since the Found was written. #2830 was the same bug and had already been fixed, so the run would have been only the pinning test.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks a filed Found to name a closed issue that looks like a duplicate; #2830 had the same probe and was fixed 2026-11-28.
   - `knowledge: Probes | a package setting such as user-parallelism is probed with nikaia run --user-parallelism yes|no FILE, no manifest needed.`
6. **Traps for the next builder:**
   - `Fact: Core | a fails-before run for a fix older than the binaries in target/bins cannot be shown without a forbidden second target/; say so under Tests: and go on.`
   - `Fact: Core | a Body line that names another issue as "Fixes #N" goes into the commit message and closes that issue; write "the fix for #N".`
7. `Fact: Async and tasks | the tests for a group inside a trait method or a task at user-parallelism yes are async_group_in_a_trait_method{,_throws} and async_group_in_a_detached_task in tests/compiler/tests (d759e3d08, f5838cca, 2026-12-01).`
