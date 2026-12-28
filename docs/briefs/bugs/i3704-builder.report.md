Result: partial
Files: crates/nikaia-std/src/compiler/project_tests.nika crates/nikaia-std/src/compiler/lowered/project_tests.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_failed_test_program_shows_its_output_against_its_stdout.nika tests/compiler/tests/a_failed_test_program_shows_its_output_against_its_stdout.stdout
Commit: Test harness: a failed test program shows its output against its .stdout as a difference
Part: #3704
Changelog: A test program whose output differs from its `.stdout` now shows the two as a difference (`-` expected, `+` printed) in the failure report.
Reviewed: c52f915a74d8f329157d8785c800afa067c46a0b166961681cd1a97c7b17fcf8
Pushed: local 2c4e7e758a2051d4b3f3edbc124c5f48b6ac4b34
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
