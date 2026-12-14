1. **Most turns:** finding how the checker could tell that a label's type views the input. I traced the emitter's `borrowing` set, then `holds_view`, then the `is_view` marking in `text_tiers.rs`, then `borrowing_types` in `views.nika`: about 12 turns. The two build cycles cost the most time. The second one was only for the summary footer line, which I spotted after the first build.
2. **Looked up that the brief could have handed me:** the engine's §3 check lives in `winnow-grammar-model/src/stream.rs` (`crossings`), and it runs per grammar, not per input. The stream walk is detected at `check_core_pilot.nika`'s `over_stream`. The test form `io::Stream::stdin()` for a block reader.
3. **Checks:** the probes on the old binary, the fails-before run with `$NIKAIA_OLD`, the filtered `stream`/`grammar_emit` tests, clippy, `cargo fmt` and pre-push were all useful. None was wasted. The only avoidable cost was the extra build cycle for the footer.
4. **One change to the brief:** "A new NK code also needs its count line in `project_check_summary`, or it shows as N other errors." That would have saved a build cycle.
5. **What the issue lacked:**
   - `rules-gap`: the issue does not name where the walk's input kind is known in the checker (`check_core_pilot.nika` `over_stream`).
   - `knowledge: Core | A grammar label's type views the input when its Ty has view set or names a type found by views.nika's borrowing_types, because text_tiers marks is_view before the checker runs.`
6. **Traps the next builder will meet:**
   - `Fact: Core | A new NK refusal code is counted as "N other errors" in the check summary unless project_check.nika's project_check_summary gets its own line and subtraction for it.`
   - `Fact: Core | winnow-grammar's ADR 27 §3 crossing check (stream.rs crossings) runs on every @stream entry, whatever input it is walked over, so an in-memory walk is refused too until #3688.`
7. **Work area:**
   - `Fact: none`. No `Facts:` topic section was named, and I measured nothing.
