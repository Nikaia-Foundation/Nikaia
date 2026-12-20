Result: done
Files: crates/nikaia-std/src/compiler/project_drive.nika crates/nikaia-std/src/compiler/lowered/project_drive.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/src/project.rs tests/compiler/tests/project_fresh_roots.nika tests/compiler/tests/project_fresh_roots.stdout
Commit: The build record is proved below the outer build's roots, handed through by the Rust host (ADR-raw-sinks-1 D17 item 7, ADR-platform-layer-v1 D5, D7 item 3)
Body: Built on the earlier run's wip/issue-2483 (applied cleanly to develop). ProjectDriveHost gains project_root and std_sources (Sysroot::resolve().root(), the sysroot's crates/); the members' roots come from drive_members and the target directory from #2482's target_dir; a nikaia test batch adds the parent of the NIKAIA_TEST_BATCH list, read in Nikaia as line 540 already does, so it needs no Rust. drive_to calls project_drive_fresh/project_drive_record directly (it is no longer sync; project.rs block_on's it). cargo_fresh and record_cargo are gone from the trait and project.rs. Every read goes through fs::Root::Dir on the root a path lies below (ProjectDriveRooted); a record, binary, dep-info or listed path below none means no record, and Cargo runs. Rust added, for #557/#125 (ADR-platform-layer-v1 D6): the two accessors project_root and std_sources in project.rs, 6 lines, each handing a value through; the Rust removed is cargo_fresh and record_cargo (8 lines).
Fixes: #2483
Tests: project_fresh_roots, a_new_source_beside_the_others_is_built (batch root), an_unchanged_build_starts_no_cargo, a_fresh_project_infers_its_ledger_once all ok on target/fast/nikaia; project_fresh_roots FAILED on $NIKAIA_OLD (777db9fbd); cargo test --lib project:: 10 ok; clippy -D warnings clean; fmt; pre-push green; lower-std fixpoint clean
Gate: green
Deviation: To build item 1 asks for one record_roots accessor or one per root: built as project_root and std_sources, with members from drive_members, target from target_dir, and the batch dir from NIKAIA_TEST_BATCH in Nikaia, so no Rust decides a root
Found: none
Needs: none
Changelog: The record that lets a build skip Cargo (#1750) is read only below the project's and its members' roots, the sysroot's crates/, the target directory and a test batch's directory; a path below none of them makes Cargo run.
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 1.6G, / 7.9G free, no new entry over 100 MB)
Reviewed: b3e178d897a1e997c0aa7d57d7838ca221366f049db9b51ed5fbce5f8c792810
Pushed: local 420df9153614414f3cf977b1e7b006eb27070e39
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
