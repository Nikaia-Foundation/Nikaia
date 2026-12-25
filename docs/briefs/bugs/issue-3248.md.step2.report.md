Result: done
Files: crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs tests/compiler/tests/an_untyped_let_lambda_put_into_two_fields.nika tests/compiler/tests/an_untyped_let_lambda_put_into_two_fields.stdout
Commit: check: the first read of an untyped let lambda a fn field keeps is a copy, so a second use of it is no move error
Part: #3248
Changelog: An untyped `let g = fn(x) { .. }` handed to two fields of fn type (`H { f: g }` then `K { g }`) compiles; its first read is a copy like a typed let's (#1031).
Reviewed: 45808fa607f76d0c0d30dbcbceda3c1da62bb23707393b3e2e04731436284dbd
Pushed: local b7bfbfc5e57a657a091a68d92f8386c8e6cf0072
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
