Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport_model.rs crates/nikaia-compiler/src/lowered/describe.rs crates/nikaia-compiler/src/lowered/diagnostics.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/parsed_tree.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered/tether.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/trust.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_kept_list_map_of_a_map_runs_element_by_element.stderr tests/compiler/tests/an_overflow_in_a_later_step_of_a_fused_chain_names_its_line.nika tests/compiler/tests/an_overflow_in_a_later_step_of_a_fused_chain_names_its_line.stderr tests/compiler/tests/an_overflow_in_a_later_step_of_a_fused_chain_names_its_line.stdout
Commit: An overflow in a later step of a fused chain names that step's line
Fixes: #3649
Body: emit_list_steps, which writes the steps of both fusions (emit_kept_maps, #2172, and the list-chain loop, #595), now starts each lambda step after the first (map, filter) on a generated line of its own; the abort table maps a generated line to the first place recorded on it, so the whole chain on one line named the first lambda's line for an overflow in any step. The kept-map test's .stderr named line 30 (first lambda) and now names 32 (the `+` that overflows). A consumer after the steps (`sum`'s addition) shares the last step's generated line, so in a chain broken over lines its overflow names the last lambda's line; the emitter has no expression spans to give that tail a row of its own.
Tests: new tests/compiler/tests/an_overflow_in_a_later_step_of_a_fused_chain_names_its_line (both settings) passes, and failed on the unfixed binary (lines 17 and 27 instead of 19 and 31); a_kept_list_map_of_a_map_runs_element_by_element, --filter overflow (10), --filter chain (49) pass; lower-std fixpoint clean; clippy clean; pre-push green (expectations, 966 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An overflow in a later step of a fused chain (`xs.map(f).map(g)`, `xs.iter().map(f).map(g).sum()`) names the line of the operation that overflowed, not the line of the chain's first lambda.
Issue: complete
Owner: none
Comment: none
Friction: nikaia fmt of emit_core_calls.nika rewrote 1400 lines of pre-#2976 shapes (#4100), so the file had to be rebuilt from HEAD plus the one hunk
Disk freed: none (target/nikaia-project-tests 765M, disk 43G free, no new entry over 100 MB)
Reviewed: d3a95f50747ac5ba4b18720a79a21ad5e27acaf3fa15ab2cb21608f89cd182d0
Pushed: local 8125601bd553b2cbe6a2c33b445c6f454b8f236a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
