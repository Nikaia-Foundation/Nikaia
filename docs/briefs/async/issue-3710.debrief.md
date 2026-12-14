1. **Most turns:** finding every gate path that asks a strategy again: `room_in`/`want`, `Waiting::own_admits`/`queues_admitted`, `admission_first` and par.rs `Admitting`. The issue named only "gate.rs `wake_by_ref`". The second biggest cost was the `null` default lowering to Rust `null`. I only found it after a build cycle.
2. **Looked up:** how a std.contracts field default works (`ledger.nika` `field_of`, ADR-331 D8); that `rt::timer::wake_at` is the timer `sleep` uses; where Part II describes `Decision`/Adaptive (20-nikaia-advance.md about line 937); and the D51 rule 5 text in adr-async-v7.md.
3. **Checks run:**
   - Two build cycles (lower-std, build, lower-std).
   - The new test on the new binary and on `$NIKAIA_OLD` (NK1107 there).
   - A before-probe that counted about 4100 asks in 100 ms.
   - Ten `nikaia test --filter` runs: admission, detached, par_iter, stage and others.
   - fmt, clippy, the `task::` lib tests, pre-push.

   Wasted: the `task::` lib run (0 tests), and one grep with a bad character class on the dry-run output.
4. **One change:** the brief should list the call sites that re-ask a strategy (`grep -n wake_by_ref crates/nikaia-std/src/task/gate.rs crates/nikaia-std/src/par.rs`). Then the whole change could be planned in the first turns.
5. **What the issue lacked:**
   - `rules-gap`: the issue named gate.rs but not the four paths (group, own, detached, par_iter) or par.rs.
   - `knowledge: Lowering | a std.contracts field default "= null" left out of a struct literal lowered to Rust "null" until emit_text.nika held_nullable mapped it (fixed in 6a82fb47)`.
   - `rules-gap`: "Adaptive sets it to T" has a flaw the issue does not mention. A flat T can let up to 2T pass between starts, so I used what is left of the beat; this is reported as the Deviation.
6. Facts for the next builder:
   - `Fact: Lowering | A std.contracts field with default "= null" lowers to None since 6a82fb47; before that, leaving it out of a literal gave rustc "cannot find value null".`
   - `Fact: Core | Filter commit.nika dry-run output with grep -vE '^[-+ @]' (the dash first in the class); a class like [+-  @] errors with "Invalid range end".`
7. Facts for the async work area:
   - `Fact: Async runtime | A strategy is asked again in gate.rs at GateState::room_in/Gate::want (group), Waiting::own_admits/queues_admitted/pump_every (own), admission_first (detached), and in par.rs Admitting::ask_again (par_iter); all go through gate.rs ask_again(cx, Option<Instant>).`
   - `Fact: Async runtime | A strategy that starts nothing, with no again set, was asked 4118 times (group) and 4100 times (own) in 100 ms (2026-12-13, before 6a82fb47); with again=10 ms the asks stay at or under 20 (test a_strategy_that_starts_nothing_is_asked_again_after_its_beat).`
