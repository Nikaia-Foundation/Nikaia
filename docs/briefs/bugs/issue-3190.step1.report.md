Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_cut_of_a_literal_beside_own_text_is_mixed.nika tests/compiler/tests/a_cut_of_a_literal_beside_own_text_is_mixed.stdout
Commit: Text tiers: a cut of a literal beside text of its own is mixed, not refused (ADR-text-representation-v2 D4, D13)
Part: #3190
Changelog: A view cut from a literal (`" a ".trim()`) handed where text of its own goes too is held as either kind, no longer refused with NK1102 or NK1106.
Reviewed: 6170515951b877a70bb6e007571b442224dbae4b430c47d49654b96a95f11a14
Pushed: local 34c301685719172f6be76f6c7b325bd2e44ba7a0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
