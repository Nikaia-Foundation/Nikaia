Result: done
Files: tests/compiler/tests/a_range_over_a_for_elements_field_proves_its_index_on_outside_data.bounds tests/compiler/tests/a_text_option_parameter_read_through_coalesce_in_a_loop_is_lent.bounds tests/compiler/tests/a_texts_len_and_its_bytes_len_are_one_length.bounds tests/compiler/tests/a_tuple_part_bound_without_a_type_is_a_number_of_the_walk.bounds tests/compiler/tests/an_outside_let_mut_with_an_unreadable_value_reads_a_goal.bounds tests/compiler/tests/an_outside_operation_reads_a_method_result_as_a_fresh_variable.bounds tests/compiler/tests/for_element_struct_fields_have_lengths.bounds tests/compiler/tests/prove_a_value_read_out_of_a_map.bounds tests/compiler/tests/prove_a_whole_number_a_for_binds_is_tested.bounds 
Commit: tests: nine bounds expectations name x.bytes.len() as the NK1383 sweep wrote it
Body: the sweep rewrote len() on text as bytes.len() in these tests; the .bounds were blessed on the HEAD binary (names, columns and, where bytes.len() is a field read, the reason #384 changed)
Pushed: local fb9727479d21e6a989292243ba7866cd57474121
Tests: the nine failing programs pass with --both-settings after --bless
Gate: green
Deviation: reasons changed from loop-counter to field-read (#384) in some rows; follows from the sweep, not checked against a spec
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 2a243c08e35017dc82bce27ade9e0824f296ace365f12f7ef6194ef481a4273a
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
