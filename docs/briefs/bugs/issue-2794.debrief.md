1. **Most cost:** very little. The one detour was `probe.nika --file`, which refused a scratchpad path, so I copied the probe to `target/`. A second small cost was the dry-run body, where I had written "Fixes #2809" in prose and had to reword it before the real commit.
2. **Looked up:** the existing tests that use `on_timeout`, and who added the matching test (`git log` on the file). The brief could have said that a test holding the issue's probe already exists, if the driver had grepped `tests/compiler/tests` for the Found's snippet.
3. **Checks:**
   - Run: the binary-vs-HEAD check, the issue's probe on HEAD, the pinning test with `--both-settings` (twice, before and after the comment edit), pre-push, and the commit dry-run.
   - Wasted: none really. The fails-before run was impossible, because every binary in `target/bins` postdates the fixing commit.
4. **One change:** the driver could grep `tests/compiler/tests/*.nika` for the Found's key lines when it files an issue. If one matches, it should name that test and its adding commit in the issue, which turns the run into a pin-only check.
5. **What the issue lacked:**
   - `rules-gap: an issue filed from a Found does not record which binary or commit the Found was probed on, so "is it fixed already" needs a search` (the issue was filed from #989's run, and the fix under #2809 came later).
   - `knowledge: Probes | scripts/probe.nika --file accepts only a path relative to the working directory, so a scratchpad probe must be copied under target/ first.`
6. Traps for the next builder:
   - `Fact: Core | scripts/probe.nika --file refuses an absolute path outside the checkout ("not a relative path below the working directory"); copy the probe to target/<brief>/ and remove it afterwards.`
   - `Fact: Core | When a later fix already pinned an issue's probe in a test, the run's only commit can be a header line in that test naming the issue, with Fixes #N, so the push closes it.`
   - `Fact: Core | A commit body must not say "Fixes #M" in prose for another issue, even a closed one; write "the fix for #M" (the commit dry-run shows the body).`
7. `Fact: none` (no topic section was named or worked in).
