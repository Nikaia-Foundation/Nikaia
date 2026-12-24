Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs tests/compiler/tests/a_with_over_a_clone_takes_a_list_of_literals.nika tests/compiler/tests/a_with_over_a_clone_takes_a_list_of_literals.stdout tests/compiler/tests/a_with_over_a_clone_takes_a_list_of_literals.stderr crates/nikaia-std/src/compiler/lowered.rs
Commit: text tiers: a `with` over a copy, or over a struct of another file, keeps what its fields take
Body: `s.clone() with { names: ["a"] }` over a `ref S` drew a false NK1106 (views given to an own-text field): `tier_struct_of` did not see through `.clone()`/`.to_owned()`, and the `with` arm skipped fields of a struct declared in another file where a literal calls `kept_unseen`. Met while building the fix for #1242 (its `scope.clone() with { caught_boxed: ... }`).
Part: #1242
Tests: a_with_over_a_clone_takes_a_list_of_literals --both-settings ok; failed on the unfixed binary with NK1106 twice
Gate: green
Changelog: Text tiers: a `with` over a `clone()` of a borrowed struct, or over a struct of another file, takes a list of literals into an own-text field without a false NK1106
Reviewed: 50cb7a224962d613c674af84ae0962c5b6eb2b8df01fa2e58f6a3009cc4809ea
Pushed: local 8ff97e97077e670f45367bfd46948acec0d3ea5c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
