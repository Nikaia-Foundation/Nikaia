Result: done
Files: crates/nikaia/src/build_eval_host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/contracts/keeps.rs crates/nikaia/src/contracts/locks.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/sync.rs crates/nikaia/src/contracts/tether.rs crates/nikaia/src/contracts/touch.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/emit/seeds.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/parsed.rs crates/nikaia/src/migrate.rs crates/nikaia/src/parsed.nika crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/src/text_tiers.rs 
Commit: parsed_view_of is Parsed::view in parsed.nika (#4182 item 4)
Body: The checker's view of a parsed file (compiler::ParsedView) is built by the Nikaia method Parsed::view in crates/nikaia/src/parsed.nika; check::parsed_view_of and its import leave the Rust, and its callers in check, contracts, emit, project, sysroot, migrate, text_tiers and build_eval_host call .view(). Net Rust in crates/nikaia/src -70 lines. LedgerOps stays Rust and moves with block B1 (Checker and Contracts, #4183), per the supervisor's comment.
Changelog: The checker's borrowed view of a parsed file is written in Nikaia (Parsed::view); check::parsed_view_of is gone.
Fixes: #4182
Reviewed: 5f00699ebafa9807e16054a255247175ba734ed60c6c54954b3df1f82bc429d9
Pushed: local 2a800628afa1695166be53528e03a3a7101b3460
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
