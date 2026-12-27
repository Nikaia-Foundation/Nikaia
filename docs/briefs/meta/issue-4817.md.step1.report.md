Result: partial
Files: tests/compiler/tests/known/a_comptime_of_a_copy_a_function_hands_back_is_the_value.nika tests/compiler/tests/known/a_comptime_of_a_copy_a_function_hands_back_is_the_value.stdout tests/compiler/tests/known/a_copy_a_call_hands_back_is_copied_where_the_value_is_wanted.nika tests/compiler/tests/known/a_copy_a_call_hands_back_is_copied_where_the_value_is_wanted.stdout
Commit: Known defect: a copy a call hands back is refused as a view where the value is wanted
Body: Two known-defect programs: a `comptime` of a type that copies handed back by a function, and the same call at a `let`, an assignment, a field, a list, `push`, a tuple, an enum part and a `return` (ADR-387 D1).
Part: #4817
Pushed: local 011b84a90423b712febc72189a7d3227b1880b71
Tests: both programs refused by the compiler at HEAD (NK1166, NK1103, NK1104, NK1105, NK1106, NK1154)
Gate: green
Changelog: none
Reviewed: 45b0fd652e3be38f12036e9074a0f33b47702b71890536f6643ef9e255452dcb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
