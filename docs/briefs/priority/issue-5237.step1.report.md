Result: done
Files: tests/compiler/tests/known/a_let_of_null_nothing_types_is_refused.nika tests/compiler/tests/known/a_let_of_null_nothing_types_is_refused.stderr
Commit: Known defect: a `let` of `null` that nothing types reaches rustc
Body: `let a = null` that no use types passes the checker and ends in NK1343; it should be NK1342.
Part: #5237
Tests: nikaia test --known --filter a_let_of_null: still fails, as it should
Gate: green
Reviewed: 58fd6a393b3f857a421785c2a6d6a223174b0aaa0dc0c20051e65131f32a6b22
Pushed: local 746a99fe6b886f371444b310c2c4b5921803789c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
