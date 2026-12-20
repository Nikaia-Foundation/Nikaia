Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/project_check.nika crates/nikaia/src/check/mod.rs
Commit: Checking a unit: the steps after the walk run in Nikaia's order
Body: ce800915 (items 1-3): project_check_adjusted replaces refuse_assumes_in_std, allow_std_helpers_in_std, allow_privates_in_own_tests for CheckHost and both sysroot callers; project_check_contracts_of picks the unit's ledger (#159, the `?? return` shape); check_unit_of passes unproved_checks unchanged, project_check_check sets allow for a dependency; fixed a defect on the way: a dependency was lowered (lower_member at != 0, and the rustc wrapper) at the program's unproved-checks and refused NK1313, now project_settings_of_a_dependency sets allow (wrapper told by NIKAIA_DEPENDENCIES). This commit: project_check_finished (NK1300 claims, keep marks and their NK1102 sites, result from) with the Rust walks as a ProjectCheckFinishing host; the three Rust step functions are gone.
Fixes: #4161
Tests: new a_dependency_is_built_at_allow_under_unproved_checks_error passes both settings (failed on the unfixed compiler: NK1313 in TMP/lib, exit 1); private_names_only_for_own_tests, unproved_checks_error_refuses/warn_names, a_dependency_types_rule_is_kept, a_dependency_default_beside, raw_sinks, own_test, ten NK1300/NK2302/NK1334/NK1335/NK1336/NK1102 tests ok; it -- keep from_ 226 ok; lib check::/project:: ok; clippy, fmt, pre-push green; lower-std fixpoint holds
Gate: green
Deviation: check_against_in still calls one step between walked and dump_accepted (finish, which hands the order to project_check_finished): dumping first would write programs NK1300/NK2302/NK1335 refuse into the accepted sweep (#705), whose check_accepted_dump_name keeps only programs with no error; the defect fix and items 1-3 share one commit (one lowered digest)
Found: none
Needs: none
Changelog: A dependency is built at unproved-checks = "allow" under a program at "error" (Part III, unproved-checks): nikaia build/run no longer refuses an unproved index inside a dependency that nikaia check accepted; the unit check's std and own-test adjustments, ledger choice and finishing order are Nikaia (#4161)
Issue: wrong I4a (built): item 2 assumed a dependency's units are checked with their package name, but lower_member and the rustc wrapper lower a dependency as a program of its own, so it was refused at the program's level; wrong I8: check_against_in cannot shrink to walked plus dump_accepted without dumping refused programs (#705)
Owner: none
Comment: none
Friction: a host trait method's plain parameter is lent (ADR-277 D17), so `fn keep_facts(ref self, facts: CheckFacts)` lowered to `&CheckFacts` and could not hand the facts over; the host keeps them and offers `adjusted` instead
Disk freed: none; target/nikaia-project-tests 1.4G, / 40G free, no new entry over 100 MB
Reviewed: f5152fff41a7dec5ef78b230008d9e69e9a1fc7083c8062fc68eb2d8fcaccef3
Pushed: local 5ee2ec4f7a01ac3ae43278606802a3def271009b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
