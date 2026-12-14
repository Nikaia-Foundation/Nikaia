1. **What cost the most:** bisecting the `lower-std` bug. One new `?.clone()` line made the lowering drop a `ref` in an unrelated function. That took about 15 turns, each needing a 30–140 s `lower-std`. The stale binary made it worse: at first I blamed it, though it was innocent.
2. **What I looked up:**
   - how `CheckState` is built: in Rust, `check/core.rs`, so I put the new maps in `CheckFacts`, which is built in Nikaia;
   - that `method_callees` keys calls by the receiver's id (`str::find`, `text::Pos::forward`);
   - how options appear on a call (`config`) and how the emitter reads them (`emit_call_option_named`);
   - where struct fields are checked (`collect_struct`);
   - that NK1284 and NK1285 were already reserved in Part III.
   
   The brief could have given all of these as *Locations*.
3. **Checks:** old-binary `lower-std`, then build, then `lower-std` twice for the fixpoint; probes on the old and new binary; filtered `--both-settings` runs (172 and 396 tests); clippy twice; pre-push. Wasted: about 8 bisection `lower-std` runs, and one forced uncached `lower-std` (`NIKAIA_LOWER_CACHE_SALT`) that only showed the fault did not come from the cache.
4. **One change:** builder.md should say "a new `.nika` that turns another function's lowered Rust into a rustc error: try an equivalent spelling once, then file it, with no bisecting". That would have saved about 12 turns.
5. **What the issue lacked:**
   - `broke I8`: still several runs of work, with no slice order past D7/D4/D2, and nothing on D8 or on positions across parameters.
   - `wrong I8`: "a number in `before` → `NK1214`" is in fact `NK1102`, the type rule's refusal.
   - `rules-gap`: D8 needs the compiler to notice a text that changes while a position of it lives, and neither the issue nor ADR-374 says so.
   - `knowledge: Core | std's method calls are found by receiver id in facts.method_callees under their std.contracts key, which is the cheapest way to tell what a call is.`
6. **Traps for the next builder:**
   - `Fact: Lowering | lower-std can lower one function differently because of an unrelated body in the same file (a ?.clone() of a map get dropped a ref elsewhere); try the spelling the file already uses before bisecting.`
   - `Fact: Core | CheckState is built in Rust (crates/nikaia/src/check/core.rs) while CheckFacts is built in Nikaia, so a new per-binding map goes in CheckFacts to avoid new Rust.`
