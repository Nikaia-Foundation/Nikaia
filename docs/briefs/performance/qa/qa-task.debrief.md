1. **Most turns:** the first `ls` of `docs/briefs/performance` dumped about 900 file names. After that, working out why `shown` flipped to by-value took a few reads. Two commits from different runs both implement #3939, and the unpushed twin overrides the pushed design.
2. **Looked up:** which of the two #3939 commits (8bfb43979 or 7d9b62379) is pushed and which is not, found with `git branch --contains`. I also looked up whether `shown` should be by value, in the newer test's stdout. The brief could have named the commit that touched the failing test's area.
3. **Checks:** I ran the single failing test with `--both-settings`, and `commit.nika` ran its dry run. I skipped `pre-push`, because only tests were staged. I did not run the test on the old binary. The unfixed state is the red line in the log, so that is a gap in "fails-before", though nothing was wasted.
4. **One change:** have the driver list in `qa-input.txt` the commit that last touched each failing test. Also tell QA not to `ls` the briefs directory.
5. **Issue lacked:** `complete`. No issue applies, since this was a QA run.
6. **Traps:**
   - Fact: Core | Two builds of one issue can both be unpushed or one pushed, and the second changes what the first one's tests pin. Run `git branch -a --contains <sha>` to see which is on `origin/develop`.
   - Fact: Core | The `docs/briefs/<lane>/` directories hold hundreds of files, so never `ls` them. Read `qa-input.txt` directly.
7. **Next builder:**
   - Fact: Emit | Small-copy `self` by value has two paths in `emit_function.nika`. One is `facts.by_value_self`, set by the checker, for copy results. The other is the `lent_twin` path, `small_copy_receiver` plus `m__lent`, for the rest. Checked 2026-12-16 at 06b65c0c.
   - Fact: Emit | `a_small_copys_self_is_lowered_by_value` and `a_read_only_self_of_a_small_copy_is_taken_by_value` pin the lowered signatures. A change to the receiver rules updates both tests. Checked 2026-12-16 at 06b65c0c.
