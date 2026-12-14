Result: partial
Files: crates/nikaia-std/src/text_pos.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/regex.rs crates/nikaia-std/std.contracts crates/nikaia-std/src/compiler/check_arith.nika crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arith.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/text_pos_cuts_at_a_match.nika tests/compiler/tests/text_pos_cuts_at_a_match.stdout tests/compiler/tests/text_pos_takes_no_arithmetic.nika tests/compiler/tests/text_pos_takes_no_arithmetic.stderr
Commit: A text position is a text::Pos: s.start(), s.end(), a regex match's start/end, and the cuts before/after/between (ADR-374 D1-D3)
Part: #743
Changelog: A text is cut by name at its own positions: text::Pos (s.start(), s.end(), a regex match's start and end), s.before(p), s.after(p), s.between(p, q); + on a text::Pos is NK1191 (ADR-374).
Reviewed: 7aa33b671aea246fcb422b39f71034869ac67d23826cda9bea183e3c578fe151
Pushed: local 71a74e374b4fa1a85636850d2641edc0eec2d87e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
