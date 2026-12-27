Result: done
Files: crates/nikaia-std/src/compiler/check_walks.nika crates/nikaia-std/src/compiler/lowered/check_walks.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/races_file_open_with_an_option_by_name.nika tests/compiler/tests/races_file_open_with_an_option_by_name.stderr
Commit: A task that opens a file with an option given by a name is checked for races
Body: Probe `fs::open("log.txt", root; write: on, append: true, create: true)` in one task beside `fs::write("log.txt", ...)` in another printed `Checked q.nika`; now NK2104 "Both reach file `log.txt`" (Part III C.4, ADR-races-v1 D2). Cause traced: check_walks.nika `check_walks_note_handle` read `fs::open` by its shape only when every option value was a bool literal (its doc said "literals or names"), so `check_walks_task_operations` returned null and the task was skipped; an option given by a name is now accepted (what the opening reaches does not depend on it; an `append:` not the literal `true` is not read as appending, the conservative reading). Other calls with options stay unaccounted without NK2127, as order.nika `reduce` records them Opaque (NK2127 is for calls with no touch set, ADR-async-v7 D46).
Fixes: #3381
Tests: new races_file_open_with_an_option_by_name failed on $NIKAIA_OLD (no refusal), passes --both-settings; `nikaia test --filter races` 21 passed; lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A task that opens a file with `fs::open` and an option given by a name (`write: on`) is now checked against the tasks beside it (NK2104) instead of being skipped without a word.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, / 12G free)
Reviewed: 44c31b23d1660776725f3f607897674913286b73bcf98ae7671769a56c468284
Pushed: local 5013f2f45e1dc83702e3649db04844518c895811
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
