Result: partial
Files: crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_literals.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_encode.rs crates/nikaia-compiler/src/nikaia.proofs docs/builder-facts-lookup.md guide/prover.md
Commit: The bounds walk's rounds settle by removal, without a cap (ADR-prover-graph-v1 D4)
Body: Item 4 of #4044. Derived preconditions start assumed and only shrink: derived_settle removes a claim a call site did not prove, and the callee is walked again with what stands, its answers and proofs replacing the last walk's (per-body `parts`, merged once settled). rules_rounds, frame_rounds, the D32 range-proposal loop's `assumed.len()` cap and the returns rounds' cap go: frames only grow, ranges only narrow (a meet with the last round), returns only lose claims after the first round proposes them (`bounding_returns_kept`), a fixed length assumed being asked again with the filled measures. WALK_VERSION 11.0: one site proves less (check_literals `first + 1`).
Part: #4044
Changelog: The bounds walk settles its derived preconditions, field rules, frames and return claims by removing what does not hold, with no cap on rounds (ADR-prover-graph-v1 D4).
Reviewed: ee86e550665fd3359cc94e1bdb0fa182de42dc2062a966ecd97c91b14d233ca8
Pushed: local 93fd0ca2ec75dcf78aa69a046cb9362ab148fd88
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
