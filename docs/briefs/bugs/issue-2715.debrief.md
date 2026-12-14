1. **Most time:** the build cycle and the 39 stream and `par_fold` test programs, run under both settings, took most of the wall time. Tracing the cause took few turns. One turn went to `scripts/probe.nika --file`, which refuses a path in the scratchpad, so I ran the probe with `nikaia run` from the scratchpad instead.
2. **Looked up:** I had to find out myself that the issue named 2 sites but there were 8 (the reader, the per-item walk, both `par_fold` pieces sites, and the cross-package one in `emit_core_calls.nika`). I also looked up that `nikaia_std::runtime::line_breaks()` is public, and that the generated `_pieces` function clones the context (`S: Clone + Debug`), which `LineBreaks` derives.
3. **Checks:**
   - Ran: the probe, the cycle, a second build plus `lower-std` for the fixpoint, the new test on `$NIKAIA_OLD` (fails-before), the 39 grammar tests under both settings, `cargo check --features compiler`, clippy, fmt, `pre-push`.
   - Wasted: the fixpoint rebuild. Only string literals in the emitter changed, so the lowered output could not move.
4. **Change to the brief:** for an "emitter writes X" defect, tell the builder to grep every place that writes the same text before the first build. Here it found the three extra files at no cost.
5. **What the issue lacked:**
   - `broke I7`: the cause named 2 sites, `emit_core_leaves.nika` and `emit_stream_walk`. The same text sits in `emit_stream_reader`, the per-item walk and both `par_fold` pieces sites (one in `emit_core_calls.nika`). I7 asks that a traced cause's other forms be checked and named.
   - `knowledge: Lowering and lower-std | the in-memory grammar entries in grammar.rs hand runtime::line_breaks() as the parse state, and every context the emitter writes must match them.`
6. Traps for the next builder:
   - `Fact: Probes | scripts/probe.nika --file takes only a path below the working directory; run a scratchpad probe with target/fast/nikaia run FILE from the scratchpad instead.`
   - `Fact: Lowering and lower-std | a grammar context the emitter writes as winnow_grammar::ParseContext::<()> fails NK1343 on any grammar that writes same_line; write it with emit_grammar_context(words) in emit_grammar.nika.`
7. For the next builder in this area:
   - `Fact: Grammar emission | the context a grammar entry parses with comes from emit_grammar_context in emit_grammar.nika, and the only one left that builds an empty state is the decode harness in grammar_decode.nika (2026-11-30, 3e7c24c4).`
   - `Fact: Grammar emission | the 39 tests/compiler programs that use @stream or par_fold pass under --both-settings in one run, selected with one --filter per name (2026-11-30, 3e7c24c4).`
