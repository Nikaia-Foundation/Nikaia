Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/parser_grammar.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/check_tree.nika tests/compiler/tests/check_tree.stdout
Commit: The inner `??` of `a ?? b ?? c` keeps its place in the source
Part: #5037
Body: The fallback rule built the inner `Coalesce` of a chain without a place, so the syntax tree gave it no line and a step of the type checker there could not be joined to its node. The rule and its twin for the head of an `if` now take the place of what they read, in both parsers, which have to agree on every node's place: `parser_grammar.nika` and the Rust one (`crates/nikaia/src/parser/mod.rs`; existing Rust, two rules, for #557 / #125).
Tests: `check_tree` has a chain over three lines and one in the head of an `if`; the inner nodes have their own line, start and end. Parser comparison over all sources, `check_walk*`, the tests of `??` and of `T?` (203) and the Rust parser tests (19) pass.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The inner `??` of a chain `a ?? b ?? c` has its place in the syntax tree.
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 634ffe5d3ac185a78803fc297e7d1301fe4439695ce76a111a0ba135617158c1
Pushed: local cc51b0eb41856c486f97530159714efab5091e2d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
