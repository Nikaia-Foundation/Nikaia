Result: done
Files: crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs
Commit: The build-time bundle starts on its own worker as soon as a parsed file's comptime calls code
Body: Nikaia decides when to start: comptime_bundle_wanted (comptime_bundle.nika) is true when a comptime value calls a function by name or calls a method. Rust added for #557/#125 (ADR-platform-layer-v1), spawn and hand-over only: comptime_run.rs bundle_ahead (one named thread behind a Mutex, so a second start is a no-op), ahead_ended (joins it; bundle() joins first, so two builds never run at once), bundle_ahead_for; Gathered::parsed in modules.rs; a hook in sysroot.rs lower_package_in_book after parse; a join at the end of lower_std; a hook in project.rs inferred() before the ledger, used by check/build/test when the build-time dir exists.
Fixes: #4407
Tests: cold lower-std, fresh git-archive copy, new salt, NIKAIA_SYSROOT=copy, 2026-12-20: HEAD 40777909c wall 119.6 s, logic files 16.06 s, check 17.50 s, check sv_num 14.98 s; after: wall 110.1 s, files 1.67 s, check 3.10 s, check sv_num 0.63 s; diff -rq of both copies' crates/ and packages/ is empty; nikaia test --both-settings --filter comptime 46 passed; unit tests sysroot:: 8, project:: 10 ok; clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A cold lower-std or check no longer stops for about 14 s at the first comptime that runs code while Cargo builds the build-time bundle: the bundle now starts on its own worker once the parsed files show it is needed, alongside the ledger inference.
Issue: met I1-I13; for item 3, value_key still waits for the bundle's stamp, but that wait is covered by the build started ahead. Note: with the checkout's own std (NIKAIA_SYSROOT unset) the bundle record stays warm across copies, and HEAD's sv_num wait was only 2.04 s; the 15 s shows only when the std path is new.
Owner: none
Comment: none
Friction: none
Disk freed: scratch copies target/scratch-4407 removed; cache 2.2G, disk 14G free (81%), no new cache entry over 100 MB
Reviewed: 74598970eeb9b9b222e9d98f995d830f66fe194d42631c889c8e439fb4444236
Pushed: local d779cd82bf244dd752aca6a353fd823a9cfb7aaa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
