1. **Most time.** Two build cycles of 10–15 min each. The second was needed because the first probe hit rustc on the undeclared `'a` in the fold closure; the engine's `for<'a>` `each` showed up only after that build. Finding the winnow-grammar source in `~/.cargo/git/checkouts` also took a few turns.
2. **Looked up.** How a sequence type is written: `Seq[T]` can't be written at all (ADR-105 D4, found through `par_iter_to_a_function.nika`). Where `TierAsk` is built (`crates/nikaia/src/text_tiers.rs`, at parse time, no Build settings). Where the thread walk is emitted (`emit_core_leaves.nika` `emit_core_grammar_entry`, `emit_core_calls.nika`). That the emitter's view-holding test is `borrowing`/`tethered`. That emitter refusals carry a code as `"[NK1227] …"`.
3. **Checks.** Ran: the probe matrix, lower-std plus a fixpoint check twice, stream/grammar/yaml `events` tests, clippy on `nikaia-std`, pre-push, and the fails-before run on `target/bins`. Wasted: none, though the first cycle's fixpoint rebuild repeated what the second cycle did anyway.
4. **One change.** Have the brief state the engine's `slice_each` signature, `impl for<'a> FnMut(&Item<'a>)`. A builder would then know before the first build that a view item can't leave the closure.
5. **What the issue lacked.**
   - `wrong I5`: item 5 asks for NK1359 "on a stream handed back from a function", which can't be written: no `Seq[T]` in signatures (ADR-105 D4).
   - `rules-gap`: item 3 assumed items are lent at the input's lifetime. The engine's `each` is higher-ranked, and no rule asks an issue to check an external crate's signature.
   - `knowledge: Core | the tier pass runs at parse time (refine_with) and gets no Build settings, so offered_to_rust is not known there.`
6. **Traps.**
   - `Fact: Core | No program can write Seq[T] or Par[T] in a signature (ADR-105 D4), so a stream can never be handed back or passed to a function.`
   - `Fact: Checker and views | winnow-grammar's parse_<rule>_slice_each takes each: impl for<'a> FnMut(&Item<'a>) (winnow-grammar-macros/src/codegen/stream.rs, rev e417f40), so an item that holds a view cannot be kept outside the closure.`
   - `Fact: Checker and views | A grammar emit that writes an item type inside a closure must rename 'a to '_ (emit_renamed_lifetime); a stream rule that hands back a count declares no 'a.`
7. **Next builder (grammar streams, a new topic).**
   - `Fact: Grammar streams | Thread walks: emit_core_grammar_entry (emit_core_leaves.nika), emit_call_grammar (emit_core_calls.nika) and emit_stream_walk (emit_grammar.nika). NK1359 is emit_stream_thread_refused; owned items are own_stream_items (text_tiers.nika).`
   - `Fact: Grammar streams | yaml-deep stream walk 168.9M instructions, in memory 157.6M (callgrind, faae3601, 2026-11-22); unchanged by 076c3135 because Event stays owned until #2735.`
