Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/parse_errors.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/parse_errors.nika tests/compiler/tests/a_top_level_let_is_told_it_is_a_comptime_constant.nika tests/compiler/tests/a_top_level_let_is_told_it_is_a_comptime_constant.stderr tests/compiler/tests/known/a_top_level_let_is_told_it_is_a_comptime_constant.nika tests/compiler/tests/known/a_top_level_let_is_told_it_is_a_comptime_constant.stderr
Commit: parse errors: a top-level let is told it is a comptime constant
Body: Two commits: "parse_errors.nika in fmt's style" (HEAD's file was not in fmt's style, format alone) and the fix. a_better_reading gets a case for `let` at a line start outside every bracket: same headline, help naming the line rewritten as `comptime` (`let mut` drops `mut`), offered only where that rewrite parses further (`let (a, b) = …` keeps the plain message).
Fixes: #4051
Tests: a_top_level_let_is_told_it_is_a_comptime_constant moved by `nikaia test --known`, passes, and FAILED on $NIKAIA_OLD (40aa36d18); probes `let mut count = 4 * 1024`, a top-level let after main, `if let` in a function (unchanged reading), `let (a, b)` (plain message) all as intended; pre-push green incl. expectations (929 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A top-level `let` is refused with a help that names its `comptime` form.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests absent; / 52G free of 252G)
Reviewed: a6135ed1b93ef51d9f999d5fa0bf5c03ccdce140624a15d29ce293472949abf6
Pushed: local a182ef4c1098b50c7ae5f9a35b2fc04ec8ac0fa8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
