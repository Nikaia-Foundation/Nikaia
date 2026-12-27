1. **Most time:** the two lower-std/build cycles, about 10 minutes each, plus the background pre-push expectations step. The first cycle was half wasted. The struct option worked, but `String?` did not, because `does_not_copy` leaves text out. I only found that by reading the function after the build.
2. **Looked up:** where an untyped `let` over a place is typed as a view (the `lent_lets` branches in `check_core_stmt.nika`), and the tuple-only `check_core_a_lent_tuple`. The brief could have handed me the HEAD commit for #3741 (same file and function family) as the starting point. I also looked up ADR-text-representation-v2 D7 (a copy is never inserted), to decide between refusing and copying.
3. **Checks run:** the probes on old and new binaries, two cycles, `--known` and `--filter` test runs, pre-push twice (the expectations step was needed: it caught one help line), and clippy on `nikaia-compiler`. Wasted: the first cycle, which a read of `does_not_copy` before building would have saved. `nikaia fmt` was also wasted: it rewrote others' pre-#2976 hunks, and I had to restore my copy by hand.
4. **One change:** in builder.md, say "before building a checker change, run one probe per type family (text, struct, tuple, number), and read every guard in the path that may leave text out".
5. **Issue:**
   - `broke I7`: the cause was unmarked ("cause unknown"). The sibling #3741 had just fixed `return v[j]` in `check_core_leaves.nika`, a strong lead the issue did not name.
   - `knowledge: Core | the prompt's "State of the issues" leaves out issues the previous HEAD commit touched (#3741), though that commit is the nearest prior work.`
6. Traps:
   - `Fact: Lowering and lower-std | check_core_leaves' does_not_copy returns false for String (text is the tiers'), so a lent-value rule built on it misses String? unless it also asks takes_away.`
   - `Fact: Core | nikaia test --bless records no .stderr for a new test without one; create it empty with ': > NAME.stderr' first.`
   - `Fact: Core | the help for copying an option must say ?.clone(): n.clone() on a T? is NK1125.`
7. `Fact: none`
