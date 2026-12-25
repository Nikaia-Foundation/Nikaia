Result: partial
Files: tests/compiler/tests/known/a_methods_failure_is_caught_and_handed_on_in_its_own_channel.nika tests/compiler/tests/known/a_methods_failure_is_caught_and_handed_on_in_its_own_channel.stdout tests/compiler/tests/known/a_method_fails_with_what_its_function_parameter_throws.nika tests/compiler/tests/known/a_method_fails_with_what_its_function_parameter_throws.stdout
Commit: tests: known defects, a method's failure channel and its parameter of code
Body: Two defects as probes, alone, before their fixes: `from(p)` is not inferred for a method's parameter of code (a function value fails outside its set at run time), and a `catch` by type over a method's failure, or a `?` of a boxed failure into a typed channel, is refused by rustc (NK1343).
Part: #3835
Changelog: none
Reviewed: a4a0e8a48ac0697fa4ee052c65bad3feadfb2072043f094abd37d8239cedd5e6
Pushed: local d837b6dacb5997c7a9fc01a93c6dd8eda3ebcc72
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
