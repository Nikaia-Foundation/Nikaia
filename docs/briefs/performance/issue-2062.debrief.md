1. **Most time:** seven lower/build cycles of 10–13 minutes each. A change to a `bounds_*.nika` file re-proves std, so each try at the one-third figure cost a full cycle. The checker defect also took a separate bootstrapping round: `for` over `ref Vec[i64]` returning a method bound `&i64` and drew rustc E0308.
2. **Looked up:** where callgrind put the cost after the first cut. That was `rules_capped_grown` and `bounding_forget_parts` (string-set `variables` and `mentions` per fact), not only `bounding_nearest`. Also which arena writers bypass `push` (52 `walk.arena.nodes` sites, `built`, `prove.rs`). The brief could have named both.
3. **Checks run:** callgrind on three programs per build, the tests/compiler filtered run (110 passed), the logic package tests (50), clippy, fmt, pre-push, and the commit dry run.
   - Wasted: the cycle where `mentions` looked up its name in the map on every call. Costs went from 1.48G to 8.1G; a one-function callgrind of a small probe would have caught it before a full cycle.
4. **Change that would save most:** builder.md should say that a cost target touching `bounds_*.nika` gets profiled per caller (`--tree=caller`) before the first edit. The cost list should be fixed up front, not found one 12-minute cycle at a time.
5. **What the issue lacked:**
   - `broke I7`: the cause "40 % in bounding_nearest" is not marked `traced`. Cutting it alone gave −21 %; the other third sat in the `mentions`/`variables` callers in `bounds_rules`.
   - `rules-gap`: no rule asks a performance issue to list the second- and third-largest cost holders that a target figure will need.
   - `knowledge: Lowering | a for over a method returning ref Vec[i64] bound &i64 until 95103cfb.`
6. **Traps for the next builder:**
   - `Fact: Core | a change to any bounds_*.nika re-proves std, so one lower/build/lower/build cycle takes 10–13 minutes; batch every edit before one cycle.`
   - `Fact: Lowering | TermArena.nodes is pushed directly by prover builders, so per-node tables in the arena must catch up lazily (read_all); only the bounds walk keeps them complete.`
   - `Fact: Lowering | a BTreeMap[String, _] lookup inside a hot per-fact predicate costs more than walking a small term; look the name up once per caller and pass the number.`
