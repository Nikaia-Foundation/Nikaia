1. **Most cost:** the first `project_fresh_roots` run failed on a stale binary, and I rebuilt before the real failure showed. After that, finding the cause meant reproducing the build by hand with a logging `cargo` shim. That took one build of about 36 s.
2. **Lookups the brief could have handed me:** which commit added `cargo tree` to a cold build (5c7fb99d4, ADR-002 D7), and that `drive_cleanup` and `target_has_answers_each_named_level_at_build_time` time out under load. I also had to look up `--bless` for a test filter.
3. **Checks:** I ran four tests: `project_fresh_roots`, `an_unchanged_build_starts_no_cargo`, `drive_cleanup` and `target_has_answers_each_named_level_at_build_time`. The `cargo build` was a no-op, since the binary was already current. I skipped clippy and `pre-push.nika` because only two `.stdout` files changed.
4. **One change:** tell QA to rerun each failed test alone first, and to treat "timed out after 300 s" as load, not a defect. That would have cut the investigation.
5. **What the issue lacked:**
   - `complete`: the input listed the failing lines, the diffs and the unpushed commits.
   - `knowledge: Core | A red step whose cause is already on origin/develop (here 5c7fb99d4) is still QA's to fix forward; check with git merge-base --is-ancestor.`
6. **Traps:**
   - `Fact: Core | A "timed out after 300 s" in a short-checks run is load; rerun that test alone before looking for a cause.`
   - `Fact: Scripts | A test that counts Cargo starts (project_fresh_roots, an_unchanged_build_starts_no_cargo, a_new_source_beside_the_others_is_built) changes when a cold build adds a cargo call. Find the new call with a logging cargo shim and bless the .stdout.`
   - `Fact: Core | The mtime of target/fast/nikaia can predate a merge commit that touched crates/; cargo build then says Finished in 0.08s and the binary may still be stale.`
7. **Topic section:** none worked. `Fact: none`.
