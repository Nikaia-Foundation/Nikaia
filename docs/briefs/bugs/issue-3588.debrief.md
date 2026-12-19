1. **What cost the most:** finding out why the keep was missing. I had to work out that `Keep::put` needs `B: Any`, which means `'static`, and then read the #3394 commit (`made_structs`, `argument_slot`) to see why its slot is per statement. Three short probes (an owned `key`, the inline literal, and a separate `let t`) then settled the cause in about 10 turns. Reading ADR-tether-v1 D24 confirmed that the ADR rules out a copy.
2. **What I looked up that the brief could have handed me:** where `Keep::put` lives (`crates/unsafe/tether/src/lib.rs:324`) and its `'static` bound; the #3394 fix (92605852e, which says its slot is per statement); and the "never a copy" rule in ADR-tether-v1 D24.
3. **Checks:** the issue's probe, three neighbouring probes with `nikaia lower` to read the Rust, `git show` of the #3394 fix, and the disk figures. Wasted: one `scripts/probe.nika --file` call, which refused a path in the scratchpad.
4. **One change that would have saved the most:** for a struct-of-views or keep issue, the brief should say up front that `Keep` holds only `'static` values. That turns the question "fix or decision?" into a check of a minute or two.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause ("no keep planned in buffers.nika") is true, but it is on purpose. The real limit is tether's `Keep::put` bound.
   - `broke I5`: the issue gives only the let-bound shape. The inline literal in the same loop fails too, with a different message ("`line` ... outlives `'static`").
   - `rules-gap`: no rule asks an issue that follows a fix (#3394) to say where that fix stops (its slot lives only for the statement).
   - `knowledge: Lowering and lower-std | A struct of views can never go into a Keep (Keep::put needs 'static); #3394 binds a literal one in a slot that lives only for the statement, so one that escapes a loop turn has no lowering yet.`
6. **Traps:**
   - Fact: Core | `scripts/probe.nika --file` accepts only a path below the working directory, so a scratchpad probe must run as `target/fast/nikaia run F.nika` from its own directory, or be copied under `target/`.
   - Fact: Lowering and lower-std | tether's `Keep::put` and `put_viewed` take only `'static` values, so a `Node<'a>` (a struct with a view field) is never put into a keep, and `buffers.nika` (`a_struct_of_views`) skips it on purpose.
7. **For the next builder in this area:**
   - Fact: Lowering and lower-std | A struct of views made in a loop whose borrowing result goes into an outer list draws NK1343 (both the let-bound and the inline form; HEAD c9482f99f, 2026-12-19). Fixing it needs a decision first: a keep for non-`'static` values in `crates/unsafe/tether`, or an arena declared before the loop.
