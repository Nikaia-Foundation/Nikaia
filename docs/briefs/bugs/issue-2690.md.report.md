Result: done
Files: crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_numbers4.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_numbers4.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/a_read_of_a_hull_of_an_open_number_is_a_number.nika tests/compiler/tests/a_read_of_a_hull_of_an_open_number_is_a_number.stderr tests/compiler/tests/a_hull_of_an_open_number_is_typed_by_its_read.nika tests/compiler/tests/a_hull_of_an_open_number_is_typed_by_its_read.stdout
Commit: A read of a hull of an open number is refused where no number fits
Body: Reproduced on $NIKAIA_OLD (6abf4797d): `let n = SharedMut(5); let s: String = n.get()` checked, then rustc NK1343; also `Shared(5)`, `Locked(7)`, `let x = 5; SharedMut(x)`, `let g = n.get(); let s: String = g`, and `let f: f64 = n.get()`. Cause traced: `CheckState::hull` (check_reports.nika) types `SharedMut(5)` as `SharedMut[?]` (an open number is `?`), so `get()` is `Seen[?]`, and `an_open_number_where_none_fits` (check_numbers4.nika) fired only on a plain `?` with a number-shaped expression. Fix: `check_core_stmt_let` records in the new `CheckFlow.open_hulls` a `let` of a hull of an open number and a `let` of its `get()` (`an_open_hull_bound`); `an_open_number_where_none_fits` also takes a `Seen[?]` read of one (`a_read_of_an_open_hull`), asking the type under a declared stamp, so `Row { seen: k.get() }` into `Seen[i64]` still passes. Now each refuses NK1103 "This value is a number, but the `let` declares `String`." (ADR-285 D23, as `let x = 5; let s: String = x`); `let small: u8 = n.get()` still runs (typing stays rustc's inference, unchanged).
Fixes: #2690
Tests: new a_read_of_a_hull_of_an_open_number_is_a_number (.stderr, 4 refusals) failed on $NIKAIA_OLD, green --both-settings; new a_hull_of_an_open_number_is_typed_by_its_read green --both-settings (green on old too, pins the integer reads); --filter hull, seen (10), lock (43), shared_mut, open_number (14) green; lower-std fixpoint holds; no Rust changed by hand (only lowered output), so no clippy run
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A read of a lock of an open number put where no number fits is refused: `let n = SharedMut(5); let s: String = n.get()` (also `Shared`, `Locked`, a `let` of the read, a float) is NK1103 "This value is a number" instead of an internal compiler error from rustc.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk: cache 556M, / 9.6G free of 252G (76%), no new cache entry over 100 MB
Reviewed: dbf67a01cfab47dfa324b4b8fa411bf5142df3d7216493bcf1515f131fa30d74
Pushed: local 70c2f59ae18a45d8c5b8edd44b2ddfa594d67407
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
