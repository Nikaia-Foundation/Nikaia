Result: done
Files: crates/nikaia-std/src/compiler/foreign.nika crates/nikaia-std/src/compiler/lowered/foreign.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_pausing_lambda_in_an_f_string_pauses_its_function.nika tests/compiler/tests/a_pausing_lambda_in_an_f_string_pauses_its_function.stdout
Commit: A pausing lambda in an f-string hole pauses its function
Part: #2103
Changelog: Fixed: a pausing lambda inside an f-string hole makes its function pause; the sync walk now looks into a literal's holes (rustc refused the await outside an async fn).
Reviewed: d6ebc44d471d95ca1bbd9fde8b95157fc985d7148bdd76e7b80b1dbf65d49b27
Pushed: local 640d695c9a49ea53cfc3cacb199bac847b6c8d7f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
