1. Nothing large: five tool turns, about 0.41 USD. All of it went to finding out that the run was in the wrong checkout: the performance lane on `develop`, not the fannkuch lane.
2. Where the probe's code lives. The supervisor's comment named `origin/queue/fannkuch`, but I had to compare the trees to confirm that `develop` lacks it. No ADR or language lookup was needed.
3. I ran no build, test or probe. I ran a `git fetch`, a grep of `speed.nika` and `simd.rs` in three trees, the branch's log and diffstat, and the issue's comments and labels. The first full read of `develop`'s `speed.nika` was mostly wasted, as was the `docs/briefs` listing. I did not open `docs/issues.md`, so the rule numbers in my report and below come from the prompt's citations of it.
4. In the driver: do not queue an issue whose comment limits it to another lane. In `builder.md`: add to the "blocked in the first turns" rule that a named lane or branch is compared with `git branch --show-current` before anything else.
5. What the issue lacked:
   - `broke I5`: the probe edits a `speed.nika` that is only on `origin/queue/fannkuch`, and neither the Found nor *To build* says so; only a later comment does.
   - `rules-gap`: I know of no rule that a Found from a lane's unmerged branch names that branch and its commit.
   - `rules-gap`: the issue carries both the `performance` and `fannkuch` labels, and I know of no rule for which lane then takes it. That this caused the wrong pick is suspected, not traced.
6. Fact: Core | Before building an issue that names a lane or a `queue/<lane>` branch, grep the probe's names with `git show origin/queue/<lane>:PATH` and in HEAD, since a lane's program and `std` can be far from `develop`'s.
7. For the next builder in this area:
   - Fact: fannkuch-redux | On 2026-12-22 `origin/queue/fannkuch` (fe28b003b) was 39 commits ahead of and 46 behind `origin/develop`, and only it holds the vector-count `speed.nika` (`TURN`, `digits.lt(rank).first()`).
   - Fact: fannkuch-redux | The key files are `benches/game/fannkuch-redux/speed.nika`, `crates/nikaia-std/src/simd.rs` (`looked_up`) and `crates/unsafe/byte-blocks/src/lib.rs` (`ssse3::lookup`), and the lane branch changes all three.
   - Fact: fannkuch-redux | The packing cause in #4551 is still unchecked as of 2026-12-22; its settling check is the build's LLVM IR before and after SLP, and this run measured no figure.
