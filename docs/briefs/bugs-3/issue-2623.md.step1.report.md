Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/lowered/check_core_call.rs tests/compiler/tests/a_text_literal_in_a_hull_is_its_own.nika tests/compiler/tests/a_text_literal_in_a_hull_is_its_own.stdout
Partial: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: check: a text literal put into a hull is the hull's own text
Body: `SharedMut("waiting")`, `Shared(..)` and `Locked(..)` build a literal, also in a list or a tuple written there, as text of their own (ADR-281 D2, ADR-text-representation-v2 D4), as `["a"]` in a `Vec[String]` does.
Fixes: #3120
Tests: a_text_literal_in_a_hull_is_its_own green at both settings, fails on the old binary (NK1103, NK1102, NK1106)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text literal put into a `SharedMut`, `Shared` or `Locked` is text of its own: `SharedMut("waiting")` is a `SharedMut[String]` that can be handed on and set.
Issue: complete
Reviewed: a1aa5d855377ba8f50d3cbfdd651cfafdc063ad5d506a49cc59baed00afd4fee
Pushed: local ea07128f3f451c4c95444edaaa7883aee1bbe50b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
