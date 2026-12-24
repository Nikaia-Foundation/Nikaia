Result: done
Files: tests/compiler/tests/a_variable_given_back_beside_a_shadowing_name_is_read_again.nika tests/compiler/tests/a_shadowing_name_gives_the_outer_variable_nothing_back.nika tests/compiler/tests/a_part_of_a_variant_takes_what_a_field_takes.nika tests/compiler/tests/a_value_given_out_of_a_block_is_the_blocks_own.nika
Commit: Four new tests spell their ranges with an excluded end
Body: range_spelling refuses a for head with an inclusive range; 0..n is written 0..<n+1, which runs the same turns.
Pushed: local 74d7a3cd821bb34efc1363bd4608ba79f3160a5d
Tests: it mut_parameter_parts and range_spelling 19 passed; the four programs pass with --both-settings; clippy and pre-push run
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: 0
Reviewed: 6411ec85d3cd2c508ae6122a98b16ca1c3a698ce42175b1c9e721caf0a372aaf
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
