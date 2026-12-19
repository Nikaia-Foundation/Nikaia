1. **Most cost:** I ran `nikaia fmt` on whole compiler files. It rewrote about 1400 unrelated lines, because HEAD is not fmt-clean, and I had to re-apply my edits onto HEAD's text. After that, finding the emitter's copy path (`value_copy`, `value_bound`, `comptime_skipped`, `emit_takes_a_value_in`) took the most turns.
2. **Looked up:** where value copies are seeded, recorded, walked and emitted. That is check_walked `check_walked_seed`, check_core_comptime, check_program_value_copies, emit_item and emit_misc `emit_bound_slots_of`. I also had to find that the receiver grammar arm sits in both parser/mod.rs and parser_grammar.nika, and that every `Receiver` literal (prover_walk, traits, declared, check_function) needs the new field.
3. **Checks:** run once per change:
   - `--filter comptime --both-settings` (41, then 42 passed);
   - `--filter method --both-settings` (122 passed);
   - `--filter parser_grammar`;
   - the `lower-std` fixpoint, clippy, cargo fmt and pre-push.

   Wasted: the fmt round, and a first pre-push that went red only on walk-version.
4. **Change that would have saved most:** a builder.md line saying "never `nikaia fmt` a whole compiler file; pre-push checks only `cargo fmt`", plus one saying "a literal field added in a `prover_*` file needs a `WALK_VERSION` raise".
5. **What the issue lacked:**
   - `broke I5`: the probe `type Pat{...}` does not parse (it must be `struct`).
   - `broke I5`: Done when names `regex::Dfa`, which does not exist.
   - `rules-gap`: item 2 needs a design decision (where another package's copy is emitted), but the issue files it as `ready`.
   - `knowledge: Core | a method with a comptime value parameter made no copy and wrote broken Rust (NK1343); this was a defect in the area, now fixed.`
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia fmt` on a compiler `.nika` rewrites hundreds of unrelated lines; format only the lines you write, and rely on pre-push's `cargo fmt`.
   - Fact: Ledger and bounds proofs | any edit to a `prover_*`/`bounds_*` file, even a literal's new field, turns pre-push walk-version red until `WALK_VERSION` in bounds_proven.nika is raised.
   - Fact: Core | `lower-std` rewrites `crates/nikaia-std/src/runtime/nikaia.proofs` (a counterexample line) without any std change; leave it out of the commit.
7. **Value copies (new topic section):**
   - Fact: Value copies | seeding is in check_walked.nika `check_walked_seed` (functions and inherent methods `Type::method`); recording is in check_core_comptime.nika `check_core_value_copies`/`check_core_record_copy`; walking is in check_program.nika `check_program_value_copies`; emitting is in emit_item.nika `emit_item_method_copies` and the call sites in emit_core_calls.nika (`emit_call_method_copy`).
   - Fact: Value copies | copies across packages are refused by the guard `!key.contains("::")` at check_core_call.nika:1882; `lib::thrice(4)` with `comptime n` gives NK1343 (2026-12-19, b590d96f).
