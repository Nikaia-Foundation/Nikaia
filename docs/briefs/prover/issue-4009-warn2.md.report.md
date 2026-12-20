Result: done
Files: crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/project_check.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/bounds_report.rs crates/nikaia/src/main.rs crates/nikaia/src/project.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/unproved_checks_warn_names_the_pub_field_another_package_may_write.nika tests/compiler/tests/unproved_checks_warn_names_the_pub_field_another_package_may_write.stdout crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: unproved-checks = "warn" names an index resting on a pub field another package may write (NK1316)
Body: `unproved_checks` takes `warn` (cache key `/unproved-checks:warn`, flag help `allow|warn|error`); `project_check_check` asks the host at `warn` and `error`; the host's `unproved` (Rust, bounds_report.rs) runs `proven_opened` where an index stayed unproved and hands the `opened` map to `bounds_report_unproved`, which reports each site a rule over a `pub` field of a `pub` type would prove as NK1316 (warning at `warn`, error at `error`, replacing that site's NK1313) naming the fields, a note with the guard, and the help with the three ways out; other unproved checks say nothing at `warn`. Spec 30 names `warn` and NK1316. Item 3: `check --unproved-checks=warn` on packages db, json, yaml and logic gives no NK1316 (2026-12-19, on this tree), so no package needs a change; logic's four `--bounds` rows naming `SvSimplex.resumed` (sv_simplex.nika 1627-1635) prove only through loops, which the refusal walk does not use (ADR-prover-loops-v1 D10). Item 4: at `error` NK1316 is an error, as ADR-prover-found-facts-v1 D3 (00ceeaa9d) decided. WALK_VERSION 4.0 to 4.1 (`y`: the report changed, no kept walk proves differently; pre-push walk-version). Rust added: about 20 lines of host plumbing in crates/nikaia/src/bounds_report.rs and project.rs, plus the clap help text, for #557 / #125.
Fixes: #4009
Tests: new unproved_checks_warn_names_the_pub_field_another_package_may_write passes (warn, error, allow, private fields, --unproved-checks=warn flag) and fails on $NIKAIA_OLD (00ceeaa9de0b: "`unproved-checks` is `allow` or `error`, not `warn`"); unproved_checks_error_refuses_what_is_not_proved and an_index_resting_on_a_pub_field_another_package_may_write_names_it pass; cargo fmt, clippy -D warnings clean; pre-push green (expectations 945 tests, walk-version)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `unproved-checks = "warn"`: a library built at `warn` gets a warning (NK1316) at each index whose proof would rest on a `pub` field of a `pub` type another package may write, naming the field and the three ways out (a guard, a handling, a narrower field); at `error` the same site is refused as NK1316 (ADR-prover-found-facts-v1 D3, ADR-prover-refusals-v1 D5).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 568M, / 43G free, no new cache entry over 100 MB
Reviewed: 71ec3c6a19f3dbf26b08a63d9a66283483a949238be3d72e481eadb6d07d74c9
Pushed: local fe0aec7338fbd34758c3c4f0a6c93251e5965b80
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
