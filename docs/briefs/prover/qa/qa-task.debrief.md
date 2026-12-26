1. **Cost:** very little. The task file, input file and a few git commands settled it. The largest single cost was `qa-input.txt`, mostly unrelated warnings and a very long test-filter line.
2. **Looked up:** where `check.drive`'s digest is recorded (`benches/perf.baseline`, commit ec075dbbd9) and whether HEAD already held it. No ADR or language lookups.
3. **Checks:** a no-op build (0.08 s) and `perfgate --digests` (4.6 s, green). None wasted. I did not run `pre-push.nika`, since nothing changed.
4. **One change:** before starting QA, the driver should rerun the red step on the lane's HEAD and skip QA if it is green. The log was for f4f6a4584f, while HEAD 370cf0c0fa already held the fix.
5. **Work order gaps:**
   - `rules-gap`: the input did not say that commits after the checked one, including one re-recording the digest, were already on HEAD.
6. Fact: Core | A QA `check.log` can be for an older commit than HEAD, so rerun the red step at HEAD before reading briefs or diffs (qa-task, 370cf0c0fa, 2026-12-26).
7. Fact: CI and caches | `nikaia run scripts/perfgate.nika -- --digests` checks the output digests in `benches/perf.baseline` in about 5 s with a built `target/fast/nikaia` (4.6 s at 370cf0c0fa, 2026-12-26).
