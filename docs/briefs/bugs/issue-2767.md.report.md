Result: done
Files: crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs tests/compiler/tests/each_run_bundle_names_a_library_of_its_own.nika tests/compiler/tests/each_run_bundle_names_a_library_of_its_own.stdout
Commit: Name each run bundle's library for the std it is built from
Body: Cause, checked in the user cache: every bundle is built in the one shared rlib tree, where Cargo hashes the nikaia_std rlib per source path (libnikaia_std-38182670... for target/ledger-tree/crates/nikaia-std, libnikaia_std-5897edd6... for crates/nikaia-std), but the dylib libnikaia_run_bundle.so has no hash. So two run-bundle records named one library file. The bundle built from one std overwrote it under the other's record, and a script compiled against the other rlib (with std::error's new symbols) failed to link. comptime_bundle_library now adds 16 hex of the digest of the bundle's dependency lines (the std path) to the crate name (nikaia_run_bundle_<key>, nikaia_bundle_<key>), so each std gets a dylib of its own. run_fast.rs and comptime runs still name it nikaia_bundle through --extern.
Fixes: #2767
Pushed: local dfb27ed4177e47a76e6cc690b861bdea1265ab5c
Tests: new each_run_bundle_names_a_library_of_its_own (--both-settings) passes; on $NIKAIA_OLD (d7ce1aace) it failed, printing `libnikaia_run_bundle` instead of `libnikaia_run_bundle_<key>`; a_loose_file_without_main_is_refused, a_comptime_option_crosses, a_cached_comptime_asks_no_toolchain, a_comptime_runs_without_the_network_parts_of_std pass (--both-settings); a probe script through the shared cache links and runs; lower-std fixpoint clean; cargo fmt --check, pre-push green
Gate: green
Deviation: the test pins the cause (each bundle's library carries its std's key) on one std, not the two-std link failure itself, which needs two cold std builds in one test
Found: none
Needs: none
Changelog: Fixed: `nikaia run` no longer links a script against the run bundle of another `std` checkout. Each bundle's library is named for the `std` it is built from (#2767).
Issue: wrong I7: the cause was neither the run cache key nor the compiler's crates hash; the shared rlib tree's un-hashed bundle dylib was shared by the bundles of two std paths
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests absent, / has 13G free of 252G, no new cache entry over 100 MB
Reviewed: a8c30795911a466b361a45dd1818b3dcbdfe9e0226bcdf6533a435034566b3c3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-30: auto-accepted (Result/Deviation as written)
