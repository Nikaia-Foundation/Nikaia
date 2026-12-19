Result: done
Files: crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.toml crates/nikaia-std/src/nikaia.toml crates/nikaia-std/src/runtime/nikaia.toml crates/nikaia/src/main.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/unproved_checks_warn_names_the_pub_field_another_package_may_write.nika tests/compiler/tests/unproved_checks_warn_names_the_pub_field_another_package_may_write.stdout
Commit: unproved-checks defaults to warn, so a library sees NK1316 without opting in
Body: `project_settings_resolve` and `project_settings_from_env` default `unproved-checks` to `warn`; the cache key keeps `/unproved-checks:warn` for warn and "" for allow, so no entry an older allow build left under "" is reused by a warn build. The refusal text, the field doc and the clap help name `warn` as the default; spec 30 too. `lower-std` never reads the setting (only `project_check_check` does), so its output is unchanged apart from project_settings.rs and the digest; the three `within = "std"` manifests (compiler, std modules, runtime) now say `[build] unproved-checks = "allow"`, so a `nikaia check` of their files walks as `lower-std` does (ADR-prover-refusals-v1 D5, ADR-prover-checks-v2 D12). Dependencies stay at `allow` as before. The test adds a no-key case (warns), an explicit `allow` case and `--unproved-checks=allow` over no key. ADR-prover-refusals-v1 D5, ADR-prover-found-facts-v1 D3.
Fixes: #4101
Tests: unproved_checks_warn_names_the_pub_field_another_package_may_write passes, and fails on $NIKAIA_OLD (no NK1316 in the `default` case); pre-push green, including expectations (945 tests with .stderr/.stops, none re-recorded); `nikaia check` of every tests/compiler/src and tests/language/src file at the new default shows no NK1316, so no other .stdout/.stderr needed blessing; second lower-std left lowered/ as the first wrote it; cargo clippy -p nikaia clean (the Rust change is one doc comment)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `unproved-checks` defaults to `warn`: a package with no `[build] unproved-checks` gets an NK1316 warning at each index whose proof would rest on a `pub` field of a `pub` type another package may write; `std` and the toolchain stay at `allow` (ADR-prover-refusals-v1 D5).
Issue: complete
Owner: none
Comment: none
Friction: a loop of `nikaia check` over the ~40 files of packages/ beside two callgrind runs passed the 10-minute background limit and was killed with no output; per-file writes to a file are the way
Disk freed: none
Reviewed: 71341c18602106841ef445e3002835c3f338436a7601c664d8c9b0ba5be033b3
Pushed: local e6fc8f1880d27c461c0af5aadabd2d0d6e16f520
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
