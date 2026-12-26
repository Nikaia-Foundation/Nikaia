Result: partial
Files: tests/compiler/tests/a_types_rule_is_known_of_an_element_a_field_and_a_value_past_null.asserts
Commit: test: the derived upper bound of `indexed` is expected (#5520)
Body: Expected file only. `indexed([one element], 0)` on line 108 now proves `i < xs.len()` too, as `indexed_field` on line 109 already did. The test was red on the unfixed tree (b2d5588a10) as well; an earlier commit gained the bound, probably e4a42125d7 (suspected, not bisected).
Part: #5520
Tests: red on the unfixed binary, green with this expected file
Gate: green
Reviewed: b7645c16a37621392ac10c4e8122cd98cad2905f800912f0880e92e7e0705252
Pushed: local c3aeacb474de854b60dcd9d56e91efe2c3550dc3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
