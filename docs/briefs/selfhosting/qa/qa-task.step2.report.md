Result: done
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/parser_compare.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/parser_compare.rs
Commit: compiler: guard the new indexes of the catch arm's error type and the comment comparison
Body: The unproved ratchet grew by 3 in check_core_flow.nika (3de052d8b3, check_core_flow_retype_error) and by 1 in parser_compare.nika (eeb9a8188e); each is now guarded where its value arrives, and nikaia-compiler/src is back at index 978.
Gate: green
Reviewed: 0e38c8ea751e93ca271fe221372ddf79a4560f170a4d5c102fb9b90c3db2f342
Pushed: local 431e4135d1e40208625b0eaee0c0d10614780b3d
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
