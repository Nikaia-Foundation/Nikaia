Result: partial
Files: tests/compiler/tests/known/an_impl_that_keeps_a_value_its_trait_lends_is_refused.nika tests/compiler/tests/known/an_impl_that_keeps_a_value_its_trait_lends_is_refused.stderr
Commit: known defect: an impl that keeps an owned value its trait lends is accepted
Body: The probe of #5477 with values that move (a struct holding a String, a T); the issue's own probe hands a copy, which is never asked for `keep` (#1254).
Part: #5477
Tests: accepted by the unfixed compiler, where the expected output has two NK1264
Gate: green
Reviewed: bfa0562867b579dffeb0eaf1a8a9240b23fe3fbcff3ed04a2dc05eb673eeec6f
Pushed: local 9bcab4294c5331a63fbeecd3b342f4d7f8a63847
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
