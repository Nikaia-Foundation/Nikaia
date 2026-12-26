Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/check_core_places.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs crates/nikaia-std/src/compiler/lowered/check_core_places.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_let_lambda_typed_by_a_fn_field.nika tests/compiler/tests/a_let_lambda_typed_by_a_fn_field.stdout
Commit: check: a let-bound lambda put into a field of fn type is typed by the field, so the ADR-lambdas-v2 D5 example runs
Fixes: #3248
Changelog: An untyped lambda bound by `let` and put into a struct field of `fn` type (`H { f: g }` or the shorthand `H { g }`) takes the field's type, so `let g = fn(x) { 5 }` with `H { f: g }` prints 5 as ADR-lambdas-v2 D5 says, instead of NK1245.
Reviewed: 47a383a156210fe7d0128da6ff7365fbf8235905f235e97ccae162962c76da77
Pushed: local 2e198411a62f0eb0de283bf2beab2c263371a3f9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
