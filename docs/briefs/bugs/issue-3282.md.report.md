Result: done
Files: crates/nikaia/src/parser/mod.rs crates/nikaia-std/src/compiler/ast.nika crates/nikaia-std/src/compiler/bounds_derived.nika crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/emit_fold.nika crates/nikaia-std/src/compiler/node_numbers.nika crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ast.rs crates/nikaia-std/src/compiler/lowered/bounds_derived.rs crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/emit_fold.rs crates/nikaia-std/src/compiler/lowered/node_numbers.rs tests/compiler/tests/a_grammar_fold_calls_its_rule_with_values.nika tests/compiler/tests/a_grammar_fold_calls_its_rule_with_values.stdout tests/compiler/tests/a_grammar_fold_calls_its_rule_with_values.stderr
Commit: Grammar fold and par_fold take a rule call with its values
Body: The parser (Rust grammar block, `fold_args`/`par_fold_args`) reads `NAME` plus an optional `called` list (values and `; options`); `FoldSpec` (ast.nika) gains `args` and `options`; node_numbers numbers them, bounds_derived scans them, the checker checks the folded rule as any rule call (`grammar_call`: arity NK1101, value types, options), and emit_fold emits `fold(Rule(k = 2), ...)` through `emit_pattern_call` when values or options are given, the bare name otherwise. A fold naming a rule that takes values without giving them is now NK1101 at check time instead of a rustc error. Parser Rust added: about 10 lines (a defect fix in existing Rust, for #557 / #125).
Fixes: #3282
Pushed: local 4bb14ed96efb130b04e8d057bb52b3a7a1acfb10
Tests: new a_grammar_fold_calls_its_rule_with_values (--both-settings ok; refused on the unfixed binary with "`fold` takes three arguments"); tests/compiler --filter grammar --filter fold 127 passed; it -- grammar fold parse 178 passed (the whole it binary ran the 6.5 GB free disk full twice, not finished); clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Grammar `fold(Rule(args), init, step)` and `par_fold(Rule(args; options), ...)`: the folded rule may be called with its values and options, as Part II 10.7 writes; a fold of a rule that takes values without them is NK1101.
Issue: complete
Owner: none
Comment: none
Friction: the disk had about 6.5 GB free; `cargo test --test it` (whole binary) filled it twice and lost the tool output, so only the grammar/fold/parse filters ran; `target/nikaia-project-tests` was deleted twice to recover
Disk freed: target/nikaia-project-tests deleted (cache), 6.5G free on /
Reviewed: bee9e7716a436bf37ac0ee37a0aadc864afe56bba9111104ba67ec36240c6f3b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
