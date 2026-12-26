1. **Most time:** the three build and `lower-std` cycles, about 6 minutes each, and the two test runs. Reasoning took few turns. The extra cycle came from finding, after the first build, that the `for x in l { all.push(x) }` shape had lost its keep. I could have probed for that before building.
2. **What I looked up:** how the struct-literal fix from #3934 was built (`git show e8993277d`): the `literals_lend` walk, `walk.held`, `keeps_held_of` and `keeps_lent_into_views`. I also checked how a `for` binding aliases a parameter (`keeps_a_taking_walk`). The brief could have named those four functions and the earlier commit.
3. **Checks:**
   - Ran: the probe matrix on the old and new binaries, the cycle and its fixpoint, `--both-settings` on `literal`, `keep`, `list_of` and `migrate`, the `keeps::` unit tests, and pre-push.
   - Wasted: `cargo test --test it -- migrate_views3`, which matched 0 tests because those tests are now Nikaia programs, plus the `it` rebuild it triggered. The `keeps::` unit run also had 0 tests.
4. **One change to builder.md:** when a rule stops keeping a value at the point it is built, probe every way that value can leave the function before the first build (return, push, a parameter marked `keep`, `for`, an index, `pop`). That would have saved one cycle.
5. **The issue:**
   - wrong I7 (partly): it names `walk.declared_views` as the guard. The real gap was `keeps_held_of`, `keeps_lent_into_views` and the `for` alias, not only `classify`.
   - rules-gap: it puts two shapes in one Found. The moving caller is a keeps fix; the caller that reads its argument again needs a ledger and tiers decision. No rule asks a Found to split by fix size.
   - knowledge: Lowering and lower-std | The keep-mark walk (`literals_lend` true) and the ledger walk (false) differ, so a fix to the first changes NK2302 but never the lowering or NK2105.
6. Facts:
   - Fact: Lowering and lower-std | A change to the `literals_lend` keep walk must also cover `for` bindings over the local (`keeps_a_taking_walk`), or the keep of an item that leaves through the loop is silently lost.
   - Fact: Core | The `migrate_views3` checks are now program tests (`nikaia test --filter migrate`), and the `it` filter matches nothing.
   - Fact: Probes | `return l[0]` of a local `Vec[String]` is NK1343 today, while `let y = l[0]; return y` is NK1104; keep index returns out of keep probes.
7. Fact: Ledger and bounds proofs | Keep rules live in `keeps.nika` (`classify`, `keeps_held_of`, `keeps_lent_into_views`, `keeps_held_by_a_literal`); one `keeps.nika` cycle (old binary's `lower-std`, build, `lower-std`) took about 6 minutes on 2026-12-16, at be157962.
