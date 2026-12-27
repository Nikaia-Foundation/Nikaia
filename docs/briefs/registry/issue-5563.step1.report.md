Result: partial
Files: tests/compiler/tests/known/a_part_of_a_calls_list_handed_back.nika tests/compiler/tests/known/a_part_of_a_calls_list_handed_back.stderr
Commit: A part of a call's list handed back is a known defect until it is refused
Body: Text or a field read by index out of a call's list, or a field through `.first()?.`, is accepted when returned and stops in rustc; the test holds the three refusals it should draw.
Part: #5563
Gate: green
Reviewed: 3535d2f327f8785ac01ba8f3b9649bcbc16e1f7e52555f75c01ea69b8be728de
Pushed: local 4304767b3455a82ded34c594bdc6f61e5e3e10f6
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
