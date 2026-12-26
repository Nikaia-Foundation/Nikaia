Result: partial
Files: tests/compiler/tests/known/a_lambda_reading_the_list_its_method_changes_is_refused.nika tests/compiler/tests/known/a_lambda_reading_the_list_its_method_changes_is_refused.stderr
Commit: tests: a known defect, a lambda that reads the list its method changes
Body: `w.retain fn(x) { x != w[0] }` is accepted by the checker and refused by rustc (NK1343); it should be NK2305, as `w[0].push_str(w[1])` is (ADR-views-v5 D11).
Part: #4922
Gate: green
Reviewed: f115424bc4d733b8e8b2dd1203924b7cdc59adb65f2600882dd0f53f985eef69
Pushed: local eb4ede73827aa6ec17743740b005e8457d3857f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
