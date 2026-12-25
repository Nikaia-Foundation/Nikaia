Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_function_handing_back_the_empty_text_proves_no_start.stderr tests/compiler/tests/a_guard_holds_past_a_call_that_only_lends_the_name.stderr tests/compiler/tests/a_let_handed_to_a_call_in_a_loop_keeps_its_guard.stderr tests/compiler/tests/a_parameter_pushed_into_a_list_for_process_run_carries_the_sink.stderr tests/compiler/tests/a_parameter_read_back_through_a_loop_carries_the_option_sink.stderr tests/compiler/tests/a_pub_parameter_at_a_raw_sink_is_from_outside.stderr tests/compiler/tests/a_returned_local_or_a_mut_name_keeps_its_operand_proof.stderr tests/compiler/tests/an_empty_text_or_a_match_binding_proves_no_start.stderr tests/compiler/tests/a_raw_sink_help_names_a_root_apart_from_the_value.nika tests/compiler/tests/a_raw_sink_help_names_a_root_apart_from_the_value.stderr tests/compiler/tests/a_raw_sink_help_names_a_root_apart_from_the_value.stdout  crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: raw-sink help names a root apart from the value it joins (base.join(root), never dir.join(dir))
Body: prover_walk.nika's NK1308 option and options/element helps wrote a fixed `dir.join(...)`; a new `joined_root_name(written)` picks the first of `root`, `base`, `top`, then `root2`, `root3`, ... that the written value (or the list's name) does not name as a word, so the help never joins a value under a root of its own name. Eight .stderr files re-recorded (only `dir.join` -> `root.join`); WALK_VERSION 10.5 -> 10.6 (y: the help is built fresh at each finding, a kept walk holds none of it, the re-blessed tests showed the new text with the existing cache).
Fixes: #2762
Pushed: local fa6d3e8f6622f979fb537a1baa20af3a0444ecc4
Tests: new a_raw_sink_help_names_a_root_apart_from_the_value (a `root` parameter and a `root` list at process::run) failed on $NIKAIA_OLD (5d1906730, help wrote `root.join(root)`), passes --both-settings; the 8 re-recorded tests pass; pre-push green (expectations 977 tests, area-tests bounds_ prover_, walk-version, warnings); lower-std fixpoint clean; no clippy (only lowered Rust changed)
Gate: green
Deviation: none
Found: a closure handed to `String.split` without a parameter type passes the checker and rustc refuses the lowering (NK1343 "type annotations needed"): `fn names_word(written: String, name: String) -> bool { return written.split(fn(c) { !(c.is_alphanumeric() || c == '_') }).any(fn(w) { w == name }) }` with `fn main() throws { println(f"{names_word("root.clone()", "root")}") }` gives "Rustc output: type annotations needed ... This is a bug in Nikaia"; it should print `true` as `fn(c: char)` does (Part I: a checked program builds); suspected: the emitter writes the split closure without its `char` parameter type (tools/emit_* closure lowering for a pattern argument), cause not traced
Needs: none
Changelog: Fixed: the NK1308 help for a value from outside at an option sink no longer joins the value under a root of its own name (`dir.join(dir)`); the placeholder root is `root`, or `base`/`top` where the value is called so.
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 433M, / 48G free, no new entry over 100 MB)
Reviewed: d724d8e8d46a13ae87af216da190dfa405c65822b2eebb65662debde975cd94d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
