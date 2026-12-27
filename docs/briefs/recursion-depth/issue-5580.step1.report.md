Result: partial
Files: tests/compiler/tests/known/an_impl_that_keeps_code_its_trait_lends_is_refused.nika tests/compiler/tests/known/an_impl_that_keeps_code_its_trait_lends_is_refused.stderr
Commit: known defect: an impl that keeps a code parameter its trait lends is accepted
Body: The probe of #5580: `Keep` stores the function its trait's method lends, and is accepted.
Part: #5580
Tests: still failing by the unfixed compiler, which prints no NK1264
Gate: green
Reviewed: f28139bc94a51360ecb8ad32a1495f4c70edcb41aa89636095e1f9c895003300
Pushed: local d6c113d5bb134e084cd001ea7ab81df61e96af39
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
