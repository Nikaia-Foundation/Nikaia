Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_parameter_named_input_makes_no_grammar_entry.nika tests/compiler/tests/known/a_parameter_named_input_makes_no_grammar_entry.stdout tests/compiler/tests/a_parameter_named_input_makes_no_grammar_entry.nika tests/compiler/tests/a_parameter_named_input_makes_no_grammar_entry.stdout
Commit: A function whose parameter is named `input` is no grammar entry
Fixes: #5072
Reviewed: 1bc3cc04dcca996b900a781453afa038b7d0dee5a3a6e4b9417aca0ef23b3476
Body: The compiler told a grammar's entry from its contract by the error `ParseError` and a first parameter named `input`, which a function handing its own `input` to a grammar has too. The one question is now `a_grammar_entry` (`ledger_items.nika`), used by the emitter, the `@stream` check and the buffer walk: an entry's `input` is written `?`, a function's has its declared type. The known defect was committed first (08e6d8d0) and moved by `nikaia test --known`.
Tests: the probe gives `7` as two files, one file and across packages (old binary: NK1343 in one file and across packages); new test failed on the old binary and passes with --both-settings; a_stream_entry 12, grammar_stream 18, grammar_typed 4, grammar_words 6, a_stream_walk 8, a_stream_item 7 passed (both settings); it grammar_lowering:: and parse_error:: 39 passed; lower-std fixpoint, cargo fmt, clippy, pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A function whose parameter is named `input` and that hands it to a grammar is called as the function it is | It was taken for a grammar's entry, so a call of it, a `catch` around it or a `for` over its result failed with an internal error (NK1343).
Issue: wrong I7: the contract already says that a function is an entry (its `input` has the type `?`), so no new contract entry was needed
Friction: `nikaia fmt` of buffers.nika and check_grammar.nika rewrites old-style `if` heads across the whole file, so a small edit there has to be cut out of the reformatted file by hand
Pushed: local b38d229d714b29d15ae67e8b0cc90cfa842cfdfe
Disk freed: none (nikaia-project-tests 2.1G, 24G free, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
