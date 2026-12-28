Result: partial
Files: tests/compiler/tests/known/a_view_a_call_makes_beside_the_list_its_method_changes_is_refused.nika tests/compiler/tests/known/a_view_a_call_makes_beside_the_list_its_method_changes_is_refused.stderr
Commit: tests: a known defect, a view a call makes beside the list its method changes
Body: `w[0].push_str(w[1].trim())` is accepted by the checker and refused by rustc (NK1343); it should be NK2305, as `w[0].push_str(w[1])` is (ADR-views-v5 D11).
Part: #4921
Gate: green
Reviewed: f0138b65efffbe0c672c1cd572a6f6b990491951f0459acaa58ae4900b6898fc
Pushed: local 8d6df229a0b1944cd59ff23be0405b0cd2b08492
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
