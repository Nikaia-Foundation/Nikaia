Result: done
Files: crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/run_rebuilds_after_a_file_was_added_to_std.nika tests/compiler/tests/run_rebuilds_after_a_file_was_added_to_std.stdout
Commit: A warm `nikaia run` proves std unchanged by a stat of each entry its last walk listed, not by listing std again
Body: Two commits. (1) "A `??` whose fallback pauses lowers to a match..." (emit_core_flow.nika, test a_coalesce_whose_fallback_pauses): `a ?? f()` with a pausing f lowered to `index::or(a, || f().await)`, NK1343; met in this change, fixed first. (2) comptime_bundle_run_fingerprint keeps the walk's `newest:count` plus every listed directory and counted file with its mtime in `built.sources` beside `built` (format: first line the result, then `d NANOS PATH` / `f NANOS PATH`); comptime_bundle_sources_held stats each entry and, all kinds and times unchanged, takes the kept result without read_dir; anything else walks (comptime_bundle_sources_walked) and writes the list again. The list is not written where an entry could not be read (dangling link, missing crate) or where any entry changed within 2 s of the walk's start (a file added in the same file-system clock tick as its directory was read). Compiler, rustc version and RUSTC stay in the digest.
Fixes: #4582
Tests: run_rebuilds_after_a_std_path_dependency_changed and the new run_rebuilds_after_a_file_was_added_to_std (adds build.rs to std: rebuild fails naming it; removes task-block's lib.rs: rebuild fails) green --both-settings; the new test fails on $NIKAIA_OLD at "first kept its sources"; a_coalesce_whose_fallback_pauses fails on $NIKAIA_OLD with NK1343, green after; --filter coalesce (51) and --filter fallback (64) green both settings; pre-push green; clippy -D warnings clean. Measured (strace -f, warm `nikaia run hi.nika`, 2026-12-22, before $NIKAIA_OLD 3d56fdc5c, after this commit): calls before the program's execve 1254 -> 770, getdents64 140 -> 0, openat 160 -> 26 (strace -c totals 1263 -> 780); wall time over 30 warm runs, 3 rounds each, interleaved twice: before 7998-8966 us, after 7129-7703 us per run (about -1 ms).
Gate: green
Deviation: the 600-call target is not met (770): the issue's own design stats every listed entry, 376 statx (70 dirs, 306 files), which with the ~390 calls of the rest of the start is the floor of that design. Added-file test adds `build.rs` at std's crate root, not under src/, so that Cargo picks the file up and the rebuild shows.
Found: none
Needs: none
Changelog: A warm `nikaia run` no longer lists every directory of `std` before starting the cached program: it stats what the bundle's last check saw (built.sources), about 1 ms and 480 system calls less per run.
Issue: wrong I5: the target "under 600 system calls before execve" contradicts step 2, which stats each listed file and directory (376 statx here); about 770 is the floor of that design
Comment: none
Owner: none
Friction: `nikaia fmt` of emit_core_flow.nika rewrote 286 lines (pre-#2976 if-head shape, #4100); restored HEAD and applied my hunk by hand.
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted. The 600-call target was the issue's error: its own design stats every entry, so about 770 calls is the floor. The fmt friction is the known if-head shape (#4100), nothing new to file.
