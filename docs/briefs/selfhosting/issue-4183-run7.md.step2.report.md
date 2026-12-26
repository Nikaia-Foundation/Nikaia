Result: partial
Files: crates/nikaia/contracts/crate.contracts crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/trust.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/grammar_run.rs crates/nikaia/src/lib.rs crates/nikaia/src/lowered.rs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/src/testing.rs crates/nikaia/src/lowered/trust.rs crates/nikaia/src/trust.nika 
Commit: The trust analysis is Nikaia
Body: contracts/trust.rs becomes trust.nika (ADR-294 D21); its callers call the lowered functions. crates/nikaia allows the two lints clone_on_copy and single_match, as nikaia-compiler does for its lowered files.
Part: #4183
Changelog: none
Reviewed: 7e2259ace12523375ec7e2633b8b002598f94bb77be1fe4691fc4336126defda
Pushed: local 4dc56a1230aef005f787e841ccd77180284226ea
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
