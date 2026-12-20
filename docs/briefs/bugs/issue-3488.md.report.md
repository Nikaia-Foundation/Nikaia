Result: done
Files: crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_sat.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs tests/compiler/tests/a_found_floor_keeps_a_field_a_parameter_of_a_generic_type_writes.nika tests/compiler/tests/a_found_floor_keeps_a_field_a_parameter_of_a_generic_type_writes.stdout
Commit: The rule search's scan of a file beside types a parameter written with a generic struct, so SvSat's floor head is found
Body: `fields_item` (bounds_frame.nika) left a parameter `mut s: SvSmt[T]` untyped, so sv_smt.nika's `s.head = ...` was recorded as a bare `head`, which `rules_candidates` drops from every type: SvSat lost `floor head`. A parameter of any non-tuple type is now typed by its name (as `rules_typed` does since #3684); sv_sat.nika:391 `self.trail[self.head]` and two more sv_sat sites are now proved. WALK_VERSION 1.1 -> 1.2 (proves more only).
Fixes: #3488
Pushed: local 08fbf15eb165c42c6a1d9d31c9f3705a27565de9
Tests: new test failed before the fix ($NIKAIA_OLD: `checked`, `rules: none`), green after (`proved`, `rules: Sat: floor head , Sat: cap head trail`) under --both-settings; `--filter a_found_` 26 passed; packages/logic tests 62 passed; lower-std fixpoint clean; probe `check --bounds --bounds-trace sv_sat.nika:391 packages/logic/src/sv_sat.nika` lists `SvSat: floor head`, proved
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The bounds prover finds a field's floor when another file writes a same-named field through a parameter of a generic struct (logic's SvSat `floor head`).
Issue: wrong I7: the drop was sv_smt.nika's `s.head` writes through `mut s: SvSmt[T]`, named a bare `head` by `fields_item` in bounds_frame.nika, not backjump's `self.head = start` in sv_sat.nika
Owner: none
Comment: none
Friction: `check --bounds` without a trace reads a walk the user cache kept under the same walk major, so a fix that only proves more still printed `checked` until a `--bounds-trace` run; cost about 10 turns
Disk freed: none (cache 2.0G, / 4.6G free of 252G, no new entry over 100 MB); packages/logic/nikaia.proofs rewritten by my logic test run was restored, not committed
Reviewed: f88aef7b5c147301dda3c6af0128294ae97cd445f29338b880b22c7760fe2fa1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
