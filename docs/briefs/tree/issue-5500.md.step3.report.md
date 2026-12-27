Result: partial
Files: crates/nikaia/tests/it/stored_views.rs
Commit: stored_views: a local struct in a field of the struct handed back lends its parameter
Body: Belongs to 6dddf0c5, which left it out. Two pins (from the work on #585 and #813) refused `return Outer { held: h }`, while the same with the shorthand `Outer { held }` was accepted. They name no decision, and ADR-views-v5 D8 accepts it, so they now expect it accepted; both programs run.
Part: #5500
Changelog: none
Gate: green
Reviewed: 45b1d29f52222679b0093f418236c28af8a69d532b5d6ed74a57e0d8736d5511
Pushed: local af46803889ac72e871778afeccf07caa1fb07969
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
