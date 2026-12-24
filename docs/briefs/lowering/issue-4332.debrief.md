1. **Most cost:** measuring. I needed two debug builds (a pass counter and forced re-walks, then the miss reasons) and three cold `lower-std` runs, about 4 minutes each. One build was wasted: my trace code moved `seen` and rustc refused it with E0382. The real change and its checks were cheap by comparison.
2. **Looked up:** how #4306 counted its "walks" (its report gives no unit), that a cold run needs `--sysroot` on a `git archive` copy plus a fresh salt, and the `WALK_VERSION` x/y rule in `bounds_proven.nika`.
3. **Checks run:** the cold byte-identity run, the fixpoint, the 191 bounds tests, pre-push, clippy and fmt, and `$NIKAIA_OLD` re-runs of the 5 tests already red on develop.
   - Wasted: the cold run without the proofs books. It counted the same as the run with them.
   - Partly wasted: the `$NIKAIA_OLD` re-runs. #4306 had already reported those 5 as red on develop.
4. **Change that would have saved the most:** the issue should name the counting probe it was measured with (where the counter sits, what one "walk" is). Then the *Done when* figure is comparable, and one debug build settles the hypothesis before anything is built.
5. **What the issue lacked:**
   - `wrong I7`: it said the 995 asked-only re-walks keep their goals. In my run, 628 of the 632 asked-only misses have different goals too.
   - `broke I5`: its *Done when* figure (246,043) has no defined unit or command, so nobody can reproduce it.
   - `rules-gap`: a cost issue should state the settling check for its traced cause (a debug run sorting misses by reason) before it is filed as *To build*.
6. **Traps for the next builder:**
   - Fact: Ledger and bounds proofs | A change to `bounds_walk.nika` turns pre-push's `walk-version` red until `WALK_VERSION` in `bounds_proven.nika` is raised, and the raise needs one more `lower-std` plus build cycle, so raise it before the first cycle.
   - Fact: Lowering and lower-std | In a temporary trace, `let got = opt ?? continue` moves `opt`, and reading `opt` again later is a rustc E0382 in the lowered file (#1241), so clone it or use it inside the branch that holds it.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Counting walks: put a counter field in `BoundsWalk`, add one in `bounding_pass`, `eprintln` it per miss in `bounding_returns_round`, then run a cold `lower-std --sysroot COPY/crates` with a fresh `NIKAIA_LOWER_CACHE_SALT` (about 3.5 min) and tally the lines with `awk`.
   - Fact: Ledger and bounds proofs | At 201dd4990 plus #4332 (2026-12-20), a cold `lower-std` makes 3,780 walked-memo misses (5,578 `bounding_pass` calls) and 1,730 measuring walks (3,391 passes). Removing the proofs books barely moves this (5,746 walked passes).
   - Fact: Ledger and bounds proofs | Walked-memo misses by reason (same run): 4,532 with every key part equal (the first walk of a round or similar), 794 on reads alone, 628 on goals and asked together, 141 on goals and reads, 4 on asked alone, 22 involving rules.
