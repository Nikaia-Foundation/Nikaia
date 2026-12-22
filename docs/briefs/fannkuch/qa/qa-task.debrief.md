1. **Cost:** chasing the excess the driver counts on `check.gate` and `check.chain` over a run by hand (environment, process chain, cache, strace, callgrind). I did not find the cause.
2. **Lookups:** the earlier QA had already measured `brc` as over baseline without the batch. I also had to find that the 4f3d5ee93 and e8f658aac commit messages record the hand-versus-driver gap, and that the checker reads `~/.cache/nikaia`.
3. **Checks:** useful were perfgate by hand and the `brc` callgrind profile. Wasted were three further full perfgate replays of the driver's conditions, the cache experiments, and the profile of `binding_reason`, which led to no change.
4. **Brief change:** hand a repeat QA the previous run's report and debrief in `qa-input.txt`, and have it end at once when a red row already reads red without the batch.
5. **Issue:** `complete` (a QA brief carries no issue).
6. Fact: Core | A second QA on the same red reads `qa/qa-task.debrief.md` first; it holds the measurements already taken.
6. Fact: CI and caches | The driver's `/proc/PID/environ`, `setsid` and an empty user cache do not reproduce the counts its own perfgate run reads.
7. Fact: CI and caches | Files are `scripts/perfgate.nika` and `benches/perf.baseline`; measure with `target/fast/nikaia run scripts/perfgate.nika -- --only check.gate,check.chain,brc.nikaia` (about 35 s with the binaries built).
7. Fact: CI and caches | 2026-12-22, 7b83a419e, by hand: check.gate 2054296726, check.chain 1125309050, brc.nikaia 32941080; the driver's short checks read 2144815572, 1213394826, 32936208.
7. Fact: CI and caches | 2026-12-22, 7b83a419e: one `check --bounds benches/sum-chain.nika` is 562.5M Ir, with 39% in `LowerHost::inferred`, 16% in `blocked_operation` and 12% in `binding_reason` (inclusive).
7. Fact: CI and caches | 2026-12-22, 7b83a419e: one `brc` run is 16.48M Ir, 82% of it in `winnow_grammar_rt::rt::accepted`.
