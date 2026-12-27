1. **Most turns: reproducing the bug.** Rebuilding the issue's exact book with the 10.x binaries never pruned anything, and I have no 9.x binary to build it the issue's way. A one-file test package didn't prune either, because the checker's own walk asks the same questions again. Pruning only showed up with a two-file package, where the found-facts walks (the `found-` keys) ask questions the checker doesn't.
2. **Looked up:** the walk-cache flow (`kept_text`, `keep_recorded`, `walk_key_asked` taking only the major version), the cache layout (`$NIKAIA_CACHE_DIR/walks/<key>/lowered.rs`), that the book is always written when not `--locked`, and that the checker walks without the cache (`check/host.rs`, `nonnegative`). The brief could have named D19 and the walk-cache code in `bounds.rs`.
3. **Checks:** the old-binary test run (it failed, as it should), the new-binary test run, the parser-generator repro before and after, a warm-cache check that untouched kept walks are still used, the lowering fixpoint, clippy, `--lib bounds::`, and pre-push. Wasted: about 6 cross-version repro runs with the 10.0, 10.1 and 10.2 binaries, and the one-file test attempts.
4. **One change:** have the issue state its repro conditions (walk version and package shape), or require a probe that reproduces on the current line before the issue is filed.
5. **What the issue lacked:**
   - `broke I5`: no probe that fails on today's binaries; the repro depended on a 9.x walk cache.
   - `wrong I7`: the suspected cause (questions served from the cache aren't counted as asked; the owner's comment pointed at the opened walk from c7d898cea) is false. The real cause is that the walk key holds only the major version, so a record from another walker gets marked.
   - `knowledge: Ledger and bounds proofs | the checker's uncached walk asks again most single-file questions, so a pruning bug in the walk cache only shows up with the cross-file questions of a multi-file package.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | kept walks live under $NIKAIA_CACHE_DIR/walks/<key>/lowered.rs, with facts, then a "recorded" line, then "r 2"/"a KEY"/"t TRACE" lines; edit that part to fake another walker in a test.`
   - `Fact: Core | a cache test needs \`rm -r <pkg>/target\` between builds, or nothing is walked again.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | the walk cache: bounds.rs kept_text/walk_recorded/found and bounds_proven.nika bounds_walk_recorded/bounds_walk_record_ours; since d83a9123 (2026-12-20) a writing build takes a record only from its own walk version x.y (WALK_VERSION 10.3).`
   - `Fact: Ledger and bounds proofs | parser-generator with every kept walk's asks dropped: 4119 book diff lines on 1ba4e7a7b, 0 on d83a9123 (2026-12-20).`

**After the commit:** the report and the test file both changed on disk. I didn't make those changes; the commit holds my versions.
