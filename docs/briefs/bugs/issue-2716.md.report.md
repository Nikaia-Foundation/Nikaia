Result: done
Files: crates/nikaia-std/src/compiler/check_core_pilot.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_core_leaves.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_pilot.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_core_leaves.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs tests/compiler/tests/a_stream_walk_over_a_string_reads_it_as_text.nika tests/compiler/tests/a_stream_walk_over_a_string_reads_it_as_text.stdout
Commit: A stream walk over a String reads it as text (str_each), not checked as UTF-8 again
Body: New check fact text_entries marks a grammar entry argument of type String/str; emit_core_leaves (in-file for-each and thread walk) then calls parse_<rule>_str_each on AsRef<str>, and the cross-package __nikaia_walk_/__nikaia_each_ fns (emit_grammar emit_stream_walk, caller in emit_core_calls) take Result<text, bytes> and pick str_each or slice_each; Bytes and fs::Mapped stay on slice_each, which checks the UTF-8 itself.
Fixes: #2716
Pushed: local b1f449119545dc90b8b5f471fe23c38afe4fb74a
Tests: new a_stream_walk_over_a_string_reads_it_as_text green both settings; on the unfixed compiler it printed "walked as text: 0 / walked as bytes: 4" against the blessed 3/1; filters a_stream_ (14), grammar_stream (12), grammar_words_handed (2), grammar_emit_after (1) green; lower-std fixpoint clean, clippy clean, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text `@stream` walk over a `String` (in-file and across packages) now calls winnow-grammar's `parse_<rule>_str_each` and no longer copies the text to bytes and checks its UTF-8 a second time; `Bytes` and mappings still walk as bytes.
Issue: complete; I7 cause (unmarked) verified true: the lowered String walk called parse_items_slice_each at all 4 sites, which passes checked=false
Owner: none
Comment: none
Friction: none
Disk freed: none (3.7G free, above 3 GB); cache 1.5G; new entry over 100 MB: rust-library-user/c5c993aa 912 MB
Reviewed: 2d16b0f41271938c10cea5741331cb1276b8cb8bc337ea92593ecc2963d1e1bb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
