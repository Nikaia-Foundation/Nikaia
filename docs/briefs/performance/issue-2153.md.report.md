Result: done
Files: crates/nikaia/src/assets.rs crates/nikaia/src/grammar_run.rs crates/nikaia/src/specbook.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/comptime_run.rs crates/nikaia/tests/it/comptime_compiled.rs crates/nikaia/tests/it/grammar_at_build_time.rs crates/nikaia-std/src/compiler/check_reports.nika crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/grammar_run.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_reports.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered/grammar_run.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_comptime_with_an_unwritable_build_time_dir_is_refused.nika tests/compiler/tests/a_comptime_with_an_unwritable_build_time_dir_is_refused.stdout
Commit: A check handed no build-time directory computes in the shared one; an unwritable one is named in NK1127
Body: Reads::default() now carries BuildTimeDir::at(specbook::build_time_dir()) (ADR-321 D19 as amended); Reads::building_nowhere() asks for no place, used by the tests of NOWHERE and by the run's own sub-program lowerings (Emitter::new, comptime_run module body), which otherwise re-ran an option default from inside its run (stack overflow in an_options_default_is_compiled_and_recorded). New CheckWall::Unwritable { dir }, thrown where comptime_bundle_run and grammar_run cannot write or create their directory; comptime_tree turns it into NK1127 with a note naming the directory, check_reports into the grammar refusal. Earlier commit 014db694 renamed Workshop to BuildTimeDir. Rust added: the Default impl of Reads and building_nowhere (#557/#125).
Fixes: #2153
Tests: it comptime_compiled:: grammar_at_build_time:: build_time:: map_ledger:: text_tiers:: 140 passed, it filters comptime grammar option default 222 passed; tests/compiler comptime filter 16 passed; new a_comptime_with_an_unwritable_build_time_dir_is_refused passes --both-settings and FAILED on the binary from before (note said "This compiler couldn't build the program that computes it"); comptime_compiled computes test now asserts library check_program of DIVIDED gives no finding and Reads::none() lowers `const B: i64 = 1;`; lower-std fixpoint, clippy, fmt clean; grep -rni workshop crates empty
Gate: green
Deviation: item 1's check is assertions added to the existing Rust test comptime_compiled::a_check_with_a_build_time_dir_computes_the_same_comptime (it needs the check API with Reads::none()), not a .nika test, since `nikaia check` never reaches the Reads default; item 2's test makes the project's target/nikaia/build-time a plain file instead of a read-only NIKAIA_CACHE_DIR, because the run is root (read-only stays writable) and a broken cache dir breaks the bundle too
Found:
Supervisor: 2026-11-18: accepted; the Rust assertions are replaced by a `.bounds` program in "A check without its own build-time dir is tested by a .bounds program, not Rust assertions" (#2162), blocked on #2161.
Needs:
Changelog: A library check with no build-time directory computes `comptime` calls in the shared one (ADR-321 D19 as amended), and NK1127 names a build-time directory that can't be created or written; `Workshop` is now `BuildTimeDir`.
Issue: wrong I7: `nikaia check` with no project sets its directory through project::reads_for_file (building_in), not the Reads default, so a .nika test of `nikaia check` passes on the old compiler too; only the check API (check_program, Reads::none()) reaches the default
Owner:
Comment:
Friction: Reads::none() is used by internal sub-program lowerings as well as by library checks, so giving it a place made a run re-enter itself (stack overflow, found only by the it test); the two meanings now differ by building_nowhere()
Disk freed: none (cache target/nikaia-project-tests 1.7G, / 8.6G free; new entry over 100 MB: build-time/df8bcfe6… 410 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: cbb3c2bba508a0886ea9476c2c32cbcf42eedfe96c78558b48c1aceed8b2ec51
Pushed: local 49022dad4307df39689e9d2f0f7d47b1cf70d90c
