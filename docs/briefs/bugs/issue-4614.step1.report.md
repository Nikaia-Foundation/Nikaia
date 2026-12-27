Result: partial
Files: tests/compiler/tests/known/a_set_is_typed_by_what_it_is_asked.nika tests/compiler/tests/known/a_set_is_typed_by_what_it_is_asked.stdout tests/compiler/tests/known/a_set_nothing_types_is_refused.nika tests/compiler/tests/known/a_set_nothing_types_is_refused.stderr
Commit: Known defect: a set nothing types reaches rustc, and a lookup does not type one
Part: #4614
Tests: both fail on a clean build of HEAD
Gate: green
Reviewed: 685358f5bd8db8bb12227a3123800ef5172d93e655075e3fe61252cbeb145f31
Pushed: local f5edfdb9901f76400f6c0dc2c894139e390628f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
