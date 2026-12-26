Result: partial
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_check.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia/src/check/mod.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/common/mod.rs tests/compiler/tests/a_dependency_is_built_at_allow_under_unproved_checks_error.nika tests/compiler/tests/a_dependency_is_built_at_allow_under_unproved_checks_error.stdout
Commit: Checking a unit: the std and own-test adjustments, the ledger and a dependency's level are chosen in Nikaia
Body: project_check_adjusted (std's assume refusals, shape walks, std helpers, raw sinks; own tests' private names) replaces check/mod.rs's three adjustment functions for CheckHost and sysroot alike; project_check_contracts_of picks the unit's ledger (#159); a dependency is built at unproved-checks allow through project_settings_of_a_dependency, in lower_member and the wrapper (NIKAIA_DEPENDENCIES), where it was lowered at the program's level and refused NK1313.
Part: #4161
Reviewed: fc936dca12ef47b51bdddece84091061439ffe2556bb38e19f9742b7592dcc62
Pushed: local ce800915345b4390e11110669f1d30b7a918894f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
