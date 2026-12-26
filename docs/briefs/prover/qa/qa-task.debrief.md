1. **Most costly:** pinning the `check.project.all` regression to a commit. I first blamed `develop`'s 0.0.1840 from the flat profile; the caller tree showed it was the lane's `2861f2727b`.
2. **Looked up:** how `perfgate` builds its project and records digests, that `target/bins/<sha>/nikaia` holds the earlier binaries, and what `walk-version` compares against.
3. **Checks:** digests, the six perf rows, the two red tests, the walk/kept/unproved filters, `it` bounds, clippy, fmt, warnings and pre-push. One wasted pre-push cycle, because I took `develop`'s lowered file without updating the digest in `lowered.rs`. I did not rerun the whole changed-tests step as one.
4. **Best single change:** have the QA input name, for each red step, the first lane binary under `target/bins/` where it turns red.
5. **Input lacked:**
   - `rules-gap`: the red perf row and tests named no causing commit.
   - `knowledge: Scripts | pre-push's staged walk-version compares with HEAD, while the driver compares with origin/develop, so a batch that already raised WALK_VERSION shows red only locally.`
6. **Traps:**
   - `Fact: Prover | A change to when the walk runs (loops, warn walk) moves the counts in a_refuted_guess_answers_the_next_one and a_traced_walk_is_adopted_and_loses_no_proof, which a filter on "bounds" or "loop" does not run.`
   - `Fact: Core | Taking one lowered file from another commit leaves the set digest in lowered.rs stale, so run lower-std afterwards.`
   - `Fact: Scripts | A reworded --bounds reason changes check.drive's output digest in benches/perf.baseline, so run perfgate --digests before committing it.`
7. **Work area:**
   - `Fact: CI and caches | check.project.all, callgrind instructions, 2026-12-26: 3215 M at f4f6a4584f, 3558 M at e964e84f1b, 3185 M with the fix in 941e7015 (baseline 3439 M).`
   - `Fact: CI and caches | To attribute a perf row, run "nikaia check" under callgrind in a copy of benches/compile/project, set up as perf.baseline does, with each target/bins/<sha>/nikaia, then compare callgrind_annotate --tree=caller.`
   - `Fact: CI and caches | The kept-proof keys are in crates/nikaia/src/bounds.rs (question_of, asked_of, ledger_hashes); hashing a ledger without Hashed rereads every function (2026-12-26, 941e7015).`
