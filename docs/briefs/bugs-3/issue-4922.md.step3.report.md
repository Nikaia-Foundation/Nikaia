Result: partial
Files: tests/compiler/tests/known/a_change_while_a_ref_of_a_place_is_used_is_refused.nika tests/compiler/tests/known/a_change_while_a_ref_of_a_place_is_used_is_refused.stderr
Commit: tests: a known defect, a list changed while a `ref` of its element is used
Body: `let v = ref w[1]` then `w.push([3])` and a use of `v` is accepted by the checker and refused by rustc (NK1343); it should be NK2305, as `let v = w[1]` gives (ADR-views-v5 D9).
Part: #4922
Gate: green
Reviewed: ff39fc4c69c8990811979d7dc9f1209c79af28e1750a652d02601b3d6b73cad1
Pushed: local a844bbda79498418e30aae2f699d42723610337b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
