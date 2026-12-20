Result: done
Files: crates/nikaia-std/std.contracts tests/compiler/tests/a_line_read_from_standard_input_is_data_from_outside.nika tests/compiler/tests/a_line_read_from_standard_input_is_data_from_outside.stderr
Commit: io::read_line and io::read_exact hand back data from outside the program, as io::read_to_string does (ADR-365)
Part: #2242
Changelog: `io::read_line` and `io::read_exact` are untrusted sources, as `io::read_to_string` is (ADR-365): what they read is data from outside the program, and `trusted: true` marks a read whose sender the program trusts.
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: f6dd8802ef60baddac08b95aa0822147e7e529be165e526b03bddee89cb4ab83
Pushed: local 9887487c162023c5ecb8e421c9dac1b6897a4166
