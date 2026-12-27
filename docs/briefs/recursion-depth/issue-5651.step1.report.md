Result: partial
Files: tests/compiler/tests/known/a_struct_handed_to_a_trait_method_that_builds_a_value_is_read_again.nika tests/compiler/tests/known/a_struct_handed_to_a_trait_method_that_builds_a_value_is_read_again.stdout tests/compiler/tests/known/a_value_without_a_copy_or_marked_keep_is_not_read_again.nika tests/compiler/tests/known/a_value_without_a_copy_or_marked_keep_is_not_read_again.stderr 
Commit: known defect: a trait method that lends a struct takes it from the caller when an impl builds a value of it
Body: The probe of #5651 with its neighbours (an impl called directly, a list, a function that hands its parameter on), and a `File` handed to a function that builds a value that stays, whose copy rustc refuses (NK1343).
Part: #5651
Tests: both fail on the unfixed compiler (NK2105 at the first read; NK1343)
Gate: green
Reviewed: 35f9a27e2e151eae7751f9bc996a17fd72e57ad4c6b9d4f94d4df2e75443c9ec
Pushed: local d66e6fb12f567d27fa00b57b6680e14ef1c5a382
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
