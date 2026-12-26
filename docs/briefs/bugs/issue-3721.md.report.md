Result: done
Files: crates/nikaia/src/migrate.rs tests/compiler/tests/migrate_views3_a_package_with_only_rust_dependencies_is_migrated.nika tests/compiler/tests/migrate_views3_a_package_with_only_rust_dependencies_is_migrated.stdout tests/compiler/tests/known/migrate_views3_a_package_with_only_rust_dependencies_is_migrated.nika tests/compiler/tests/known/migrate_views3_a_package_with_only_rust_dependencies_is_migrated.stdout
Commit: migrate views-3 migrates a package whose only dependencies are Rust crates
Fixes: #3721
Changelog: `nikaia migrate views-3` no longer refuses a package whose only dependencies are Rust crates (`type = "rust"`): only a Nikaia dependency has a ledger the keep inference would need; the refusal now says "has Nikaia dependencies".
Reviewed: e209b75aaefc1d3ce7269e86a274925b535e8d17ab8d7a88709a71277743d8fd
Pushed: local b8e50af9d1d394a83ccc2bd8752be2c819bf328b
Body: Reproduced on HEAD 3826c9d1a: a scratch package with only `serde = { type = "rust" }` gave exit 1 "not migrated: its package ... has dependencies"; the same package without `[dependencies]` migrated (`ref String` -> `String`). Cause traced: crates/nikaia/src/migrate.rs `keeps_in_package` refused on `!manifest.dependencies().is_empty()`; it now refuses only when a dependency is not `Dependency::Rust` (a Rust crate has no Nikaia ledger, ADR-002 D1). Known defect committed alone first, moved into tests/ by `nikaia test --known`. Rust added: a 6-line condition in the existing Rust adapter migrate.rs (for #557 / #125); the adapter is not moved to Nikaia by this fix.
Tests: new migrate_views3_a_package_with_only_rust_dependencies_is_migrated failed on the unfixed binary (exit 1, refusal) and passes after; `nikaia test --both-settings --filter migrate_views3` 15/15 ok; cargo clippy -p nikaia --all-targets -D warnings clean; cargo fmt clean; pre-push expectations: a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again red, both also red on $NIKAIA_OLD (develop's, not this change).
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Friction: `nikaia test --known` moved a known test with no .stdout beside it into tests/ as passing; a known defect without its expected output should stay in known/ or be refused.
Disk freed: none; target/nikaia-project-tests 1.9G, / 37G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
