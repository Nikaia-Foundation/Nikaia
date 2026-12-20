1. **Most time:** the build cycle. `lower-std`, the build and the fixpoint took about 10 minutes of waiting, which was unavoidable. In turns, the most went to checking that the dependencies were closed: neither "#2699" nor "#2700" has a `Fixes` commit, because they were decisions that landed in merge b7a0dd43d.
2. **Looked up:**
   - how a test batch reaches the drive: `NIKAIA_TEST_BATCH`, the `own/batch-N/{project,programs,batch.list}` layout in `project_tests_batches`, and that `project_drive.nika` already reads the variable at line 540;
   - which test the earlier run saw red (`a_new_source_beside_the_others_is_built`);
   - the text of ADR-platform-layer-v1 D6.
3. **Checks run:**
   - the cycle;
   - 4 tests by filter;
   - the fails-before run on `$NIKAIA_OLD`;
   - fmt, clippy, the `project::` unit tests, pre-push.

   Wasted: the extra fixpoint build was a 0.1 s no-op, and one `cat` of the output before the build had finished.
4. **One change:** when an issue has a `wip/*` branch from an earlier blocked run, the brief should say "apply `wip/issue-N`, then build only what the decision changed", and name the decision's commit. That would have saved the dependency check and the reading of the diff.
5. **What the issue lacked:**
   - `broke I7`: the cause does not say where the batch directory comes from. It is the parent of the `NIKAIA_TEST_BATCH` list, which Nikaia already reads, so it needs no Rust accessor; To build item 1 suggests one in project.rs.
   - `knowledge: Core | A dependency settled by a decision (#2699, #2700) has no "Fixes #N" commit; the merge that writes the decision into its ADR names it ("git log --grep='2699'").`
6. Facts:
   - `Fact: Core | git apply --3way stages what it applies, and commit.nika refuses staged files: run "git restore --staged" on them afterwards.`
   - `Fact: Tests and the gate | a_new_source_beside_the_others_is_built is the test that shows a nikaia test batch keeps its #1750 record; run it after any change to project_drive_fresh or project_drive_record.`
7. Facts for the next builder in this area:
   - `Fact: CI and caches | The #1750 record's roots are built in project_drive_drive_to (project_drive.nika, around line 504): project_root, std_sources, target_dir, the members' roots and the NIKAIA_TEST_BATCH parent; ProjectDriveRooted does the reads (2026-11-22, 420df915).`
   - `Fact: CI and caches | The freshness tests are project_fresh_roots, an_unchanged_build_starts_no_cargo, a_new_source_beside_the_others_is_built and a_fresh_project_infers_its_ledger_once; the four ran by filter in a few minutes (2026-11-22, 420df915).`
