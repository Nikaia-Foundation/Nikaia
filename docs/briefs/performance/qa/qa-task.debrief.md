1. The run was short, about 10 calls. The most expensive step was the first `ls` of `docs/briefs/performance/`, which printed roughly 1,000 file names. It was the same mistake the earlier QA debrief had already flagged. Finding the cause took one more call: dumping the lowered Rust from a probe build showed the proved read is now `*(&xs[(k) as usize])`.

2. I looked up the failing test's source and the commit that changed the read form (`3b5445b1f`). The input log held the failing diff, but it did not say which commit changed the emitted text. I had to find that commit myself.

3. Checks run: `nikaia test --filter` on the failing test, which failed before the fix, then again with `--both-settings` after it, which passed. I also built a probe project to read the cache entry. None was wasted. I did not run `pre-push`, clippy or fmt, because only a `.nika` test file changed. `commit.nika` ran its dry run first.

4. Tell QA never to `ls` the lane directory. The input path is already given, and the Core facts only half-mention it. A second change: when the failing step is a `tests/compiler` program, the driver could name the unpushed commit that last touched the emitter next to the failing lines.

5. `complete`. The input held the failing test name and its diff, and the unpushed commits were listed.

6. Fact: Core | A test that edits lowered Rust in the build cache by matching a text (for example `a_wrong_proof_at_off_stops_naming_the_compiler`) goes silent when the emitter changes that text: it edits nothing, the program runs as proved, and the output shows `cache entries edited: false`. Dump a probe build's `target/nikaia/cache/*` entry (its `"rust"` field) to see the new form.
   Fact: Core | Do not `ls` `docs/briefs/<lane>/`, which holds about 1,000 files. Read `qa-input.txt` by its path.

7. Fact: Ledger and bounds proofs | On 2026-12-14, after `3b5445b1f`, a proved list read at `keep` is emitted as `*(&xs[(k) as usize])`, with no `index::at`. An unproved read is `*(&xs[nikaia_std::index::at(n)])`.
