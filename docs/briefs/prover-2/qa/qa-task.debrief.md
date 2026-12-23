**(1) Biggest cost:** bisecting `brc`'s +1.13% across the std changes on `develop`. One whole round of swaps was invalid, because `git archive` sets old mtimes and Cargo reused stale builds.

**(2) Look-ups the brief could have given:** the CI x86 perf job was skipped on the `develop` runs I checked, so `brc`'s x86 row may only be counted by lanes. Also how `perfgate` lays out and builds `target/perfgate/brc`.

**(3) Checks:** `perfgate --only` on the three rows, `task-block` tests, Miri, clippy, fmt and pre-push were all needed. The wasted runs were the four stale swaps and variant A (outlining alone).

**(4) Best change:** for a red perf row, have the brief say to first rebuild the program with `NIKAIA_SYSROOT` at the baseline commit's `crates/`, which separates std cost from compiler cost.

**(5) What the brief lacked:**
- `rules-gap`: the last commit where the red row was green, and whether `develop` alone is over.
- `knowledge: CI and caches | a red perf row on a lane can come from a develop commit no lane commit touched.`

**Still open:** about 115k instructions above the baseline are unexplained, so `brc` sits at +0.71% with little headroom. I did not build `develop`'s compiler, and did not re-measure `k-nucleotide`.

**(6) Traps:**
- `Fact: Probes | Files extracted by git archive carry the commit's mtime, so touch them and delete the program's build/target before comparing std copies, or Cargo reuses the old build.`
- `Fact: Core | A second generic path in an inlined task-block List method can change inlining in unrelated callers, so count brc after touching one.`

**(7) Next builder in this area:**
- `Fact: CI and caches | brc x86: 16,301,881 before and 16,235,663 after against baseline 16,120,481 (limit 1%), 2026-12-23, fd324238; measure with nikaia run scripts/perfgate.nika -- --only brc.nikaia.`
- `Fact: CI and caches | crates/unsafe/task-block/src/list.rs's extend uses std's path only for elements of at most 8 bytes without drop (fd324238, 2026-12-23).`
