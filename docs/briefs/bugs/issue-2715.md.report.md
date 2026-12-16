Result: done
Files: crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/emit_core_leaves.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered/emit_core_leaves.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/grammar_stream_same_line.nika tests/compiler/tests/grammar_stream_same_line.stdout
Commit: A @stream walk, a reader and a par_fold entry parse with LineBreaks state, so a grammar that writes same_line runs there
Body: Probe (the Found's program) on develop b1f449119 gave NK1343 "the grammar declares state LineBreaks, but this parse's state does not provide one ... Required by a bound in parse_items_str_each"; it now prints ab, cd!, ef (Part II 10.8, ADR-grammar-syntax-v1 D17). Cause traced as the issue said: every walk, reader and pieces entry the emitter writes built `ParseContext::<()>` (emit_core_leaves.nika the in-file walk/each and par_fold sites, emit_grammar.nika emit_stream_reader and emit_stream_walk, emit_core_calls.nika the cross-package par_fold site), while grammar.rs's in-memory entries hand `runtime::line_breaks()`. New helper `emit_grammar_context(words)` in emit_grammar.nika writes the LineBreaks context, with or without an interner, and all eight sites use it. A grammar without same_line ignores the state. grammar_decode.nika's harness (a decode tool, not a user entry) still builds a unit state and is left as it is.
Fixes: #2715
Tests: new tests/compiler/tests/grammar_stream_same_line failed on $NIKAIA_OLD (NK1343) and passes now; the 39 tests/compiler programs that use @stream or par_fold pass --both-settings; lower-std fixpoint stable (lowered diff identical after the second build); cargo fmt, clippy -D warnings, cargo check nikaia-std --features compiler clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `@stream` entry, a reader or a `par_fold` entry of a grammar that writes `same_line` compiles and runs (it was an internal error, NK1343)
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 2.4G, / 16G free; new entry over 100 MB: rust-library-user/2a83ae49... 915 MB
Reviewed: 7eff84b7cda3f0a38d3a08c4435238f80e2a4373c5fb205d4645b83086702725
Pushed: local 3e7c24c42c8b9a950ad5347811f77a6a22e3916e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
