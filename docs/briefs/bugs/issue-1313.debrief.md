1. **Most time:** the bootstrap. The first build cycle broke because HEAD's binary lowered the new `fold` with the very bug I was fixing. That forced a second cycle with `sv_smtlib.nika` set aside, about 15 minutes. Finding the cause took about 6 turns, from the `.copied()` sites to the `copied_walks` fact in `check_core_flow`.
2. **Looked up:** where a `match` subject gets `.copied()` (`emit_match_subject`, `copied_walks` set in `check_core_flow.nika`), and that map reads go in `map_read_sites`. A "Locations" line in the issue would have saved about 4 turns.
3. **Checks run:** the probe matrix on the old binary (useful: list `get` and a bound variable already worked, which narrowed the cause), the fails-before run, the new test under both settings, 19 programs that `match` over a read, the `logic` tests, `pre-push`, and the commit dry run. Wasted: the first build cycle, because the bootstrap order was wrong.
4. **One change:** builder.md should say that when a commit both fixes a lowering bug and rewrites `std`/package code that hits it, you lower the old code first, build, then restore the new code and run the cycle again.
5. **Issue judged:**
   - `broke I7`: the cause is not marked `suspected` or `traced`, and no file is named; the real cause is in the checker (`check_core_flow`), not in the lowering of the arm.
   - `rules-gap`: the issue does not warn that removing the workaround in `packages/logic` needs the fixed compiler to lower it first.
   - `knowledge: Lowering | a match subject is copied through copied_walks, set in check_core_flow.nika, only for a T? holding a view of a copy type; map reads are tracked in flow.map_read_sites.`
6. Traps for the next builder:
   - `Fact: Lowering | a commit that removes a workaround in std or packages/logic for the bug it fixes cannot be lowered by HEAD's binary; set the new .nika aside, run lower-std and build, then restore it and run the cycle again.`
   - `Fact: Core | nikaia test in packages/logic rewrites nikaia.lock (newer crate versions such as cc) beside nikaia.derived and nikaia.proofs; commit only the latter two when your change caused them.`
   - `Fact: Core | scripts/probe.nika --file takes only a path relative to and below the working directory; copy a scratchpad probe to target/ first.`
7. Topic facts:
   - `Fact: Ledger and bounds proofs | changing one function in packages/logic/src/sv_smtlib.nika (fold) moved 83 lines of packages/logic/nikaia.proofs; 54 logic tests passed (2026-11-23, b533941b).`
