Result: done
Files: crates/nikaia/tests/it/mut_parameter_parts.rs
Commit: The NK2108 fixture of a failing call gives its variant part an owned value
Body: rebuilt(x) returned x, a view (lowered fn rebuilt(x: &E) -> &E), which NK1106 now refuses in a part that owns its value; it returns E::Wrap(x) instead.
Gate: green
Changelog: none
Reviewed: 1793ea33867af4b1abec76ac7f1b43b74b463da2ec973bc6770283418b089b14
Pushed: local b5e915083afba044f47188fc0a1cfa957dc82045
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
