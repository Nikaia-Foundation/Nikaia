1. **Most turns:** the lowering cache. The fixed binary still showed NK1343 on my scratch probe. Two bisect probes later, I found the cache entry had been made before the build, and the old binary was reading entries the new one wrote. Next came `commit.nika` and `lowered.rs`, with three refusals.
2. **Looked up:** whether the uncommitted draft in the checkout was this issue's or another agent's (mtimes against the brief's). Also how `lower_mine --write` treats `lowered.rs`, and how `commit.nika` handles the digest. The brief could have said "a draft of an earlier cut run is in the tree".
3. **Checks:** probe on HEAD's binary, new test on `$NIKAIA_OLD` (fails), `lower_mine` ×3 (old binary, `--write`, fixpoint), build, test `--both-settings`, `view_list` and `list_of_views` filters, cargo check, clippy, pre-push, commit dry runs. Wasted: the `NIKAIA_LOWER_CACHE_SALT` rerun and the r/s bisect probes, all cache artefacts. Also the pre-push `lowered-digest` red, which was expected before the commit.
4. **One change:** builder.md should say that after `lower_mine --write`, `lowered.rs` is listed under `Files:` with the digest pre-push prints written in. Better, `commit.nika` should accept an unchanged `lowered.rs` and stage the digest itself.
5. **Issue:**
   - The probe used `String::new()`, which is NK1149 today, so it never reached the defect: `wrong I5: the probe stops at NK1149 before the defect; String() is the form`.
   - `knowledge: Probes | a probe run before a compiler build is served from the lowering cache afterwards by any binary until LOWERED_DIGEST changes, so change the probe's text after each build.`
6. **Traps:**
   - Fact: Probes | The lowering cache key follows `LOWERED_DIGEST`, which `lower_mine --write` leaves unchanged, so a probe run before the build answers from the cache under both binaries; add a comment line to the probe after each build.
   - Fact: Lowering and lower-std | After `lower_mine --write`, `commit.nika` refuses `lowered.rs` under `Partial:` (nothing staged) and under `Files:` (unchanged); write the digest pre-push's `lowered-digest` line prints into it, then list it under `Files:`.
   - Fact: Core | A `.running` brief whose own test and `.nika` hunks are already uncommitted in the tree is an earlier cut run's draft: check it whole first, never rewrite it.
7. **Work area:** Fact: none
