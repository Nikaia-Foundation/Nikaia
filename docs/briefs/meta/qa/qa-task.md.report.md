Result: done
Files: crates/nikaia-compiler/src/comptime_driver.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_driver.rs tests/compiler/tests/run_rebuilds_after_a_std_path_dependency_changed.nika tests/compiler/tests/run_rebuilds_after_a_std_path_dependency_changed.stdout
Commit: std-tree: a dependency added to std is optimized at the first build, not the second
Body: The kept list of std's tree was keyed without std's manifest, so the first build after std gained a path dependency (register-hint, by a merge) left it at opt-level 0, built a second nikaia-std into the shared target and overwrote the bundle library other programs load (attributes::a_computed_argument_is_read_as_its_value: undefined symbol print_bytes_full). Not caused by the batch's commits; the test passes alone.
Pushed: local 0f90b97a7c99c36ccf3803365f4f5166f09a34b8
Tests: run_rebuilds_* 2 passed (the extended case failed on $NIKAIA_OLD: "the new dependency is optimized: false"); attributes::a_computed_argument_is_read_as_its_value passes; clippy, pre-push green
Gate: green
Deviation: none
Found: a bundle's record names Cargo's uplifted `<tree>/<triple>/debug/lib<bundle>.so`, shared by every build of that name, so a second std variant built into the tree replaces the library under programs already linked (traced, comptime_bundle.nika `comptime_bundle_artifacts`/`_recorded`; seen 2026-12-24: nm of the bundles under target/nikaia-project-tests/rlib/4f5e82b2.../build showed three nikaia_std disambiguators, records name .../debug/libnikaia_run_plain_bundle_27ea7aae76197ed8.so, suite run failed `symbol lookup error: undefined symbol: _RNvNtCsb1tPEpH5e2s_10nikaia_std2io16print_bytes_full`); expected: a program loads the std it was compiled against (record the per-build out/ path, rpath to it)
Needs: none
Changelog: A dependency added to `std` is optimized by the first build after it, so no second build of `std` replaces the one running programs load.
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 49a9551c77ce1326c6bc8ec02a557dffdd58d0e599caba54b22fb5a7475ab195
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
