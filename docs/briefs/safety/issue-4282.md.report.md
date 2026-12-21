Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/view_changes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_raw_pointer_read_after_its_list_moved_into_the_keep_is_refused.nika tests/compiler/tests/a_raw_pointer_read_after_its_list_moved_into_the_keep_is_refused.stderr
Commit: Raw pointers: a pointer used after the move into the keep the compiler inserted is refused (NK2306)
Body: buffers.nika: while a pointer into a local is held, the walk notes its uses (by the statement of the local's block that holds them, string holes and inner blocks included) and the local's changes (through which pointer, or another way); after `late_puts`, a pointer taken at or before the statement a late put follows, whose place was changed only through it since, and which is used in a later statement, is NK2306 at the put, naming the taking, the use and why the buffer moves (a view handed back, kept by a parameter or an outer local, given to a task: ADR-pointers-v1 D4, ADR-tether-v1 D23). A pointer already ended by another change is left to view_changes' NK2306, so no double report; one taken after the put is accepted. view_changes.nika: its name-mention walk (vc_names_in, vc_names_in_stmt, vc_mentions_stmt) now rests on expr_names_name / stmt_names_name / stmt_mentions_name over the interner, which buffers.nika shares; behaviour unchanged. Step 1 (commit "Raw pointers: taking one with raw::address_mut and a write through it move a late put after them") made address_mut and writes changes.
Fixes: #4282
Tests: a_write_through_a_pointer_moves_the_keep_after_it (7\n7) and a_raw_pointer_read_after_its_list_moved_into_the_keep_is_refused (NK2306) both failed on $NIKAIA_OLD (NK1343) and pass; tests/compiler filters pointer, raw_, keep, tether, late: 373 passed, 1 failed; pre-push green but expectations (976 passed, 2 failed); the 2 failures (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again) fail on $NIKAIA_OLD too, red on develop; probe matrix: issue probe and a read in an f-string hole NK2306, a pointer taken after the put prints 7 7, a change by push then a read gives view_changes' NK2306 once, a write in a loop prints 3, no put prints 7 7
Gate: green
Deviation: the NK2306 for a pointer used after the inserted put is made in buffers.nika, not view_changes.nika: the put is decided by the buffer plan, which runs after view_changes and reads its give-ups, and the plan's refusals already reach the checker (contracts/tether.rs refusals_of); view_changes only shares its name walk
Deviation: step 1's test is not the issue's probe verbatim: the probe reads `p` after the inserted put, which step 2 (ADR-pointers-v1 D4) refuses, so the test reads `p` inside the statement of the write (prints 7 7) and the probe itself is step 2's NK2306 test
Found: none
Needs: none
Changelog: Raw pointers: a raw pointer used after the compiler moved its buffer into the keep (after its last change, since a view of it outlives the function) is refused with NK2306, which names the view that made the move necessary (ADR-pointers-v1 D4, ADR-tether-v1 D23)
Issue: wrong I5: the probe's expected output `7` then `7` contradicts To build item 2 and ADR-pointers-v1 D4: its `p.read()` comes after the inserted put (which lands after `p.write(7)`), so once item 2 holds the probe is refused with NK2306; wrong I7: "view_changes.nika learns where the inserted put lands": the put is decided in buffers.nika after view_changes ran (buffers reads its give-ups), so the refusal belongs in buffers.nika
Comment: #3868 Item 2 (NK2306 for a pointer used after a move the compiler inserted, ADR-tether-v1 D23) is built by the fix for #4282: buffers.nika refuses a pointer used after a late put into the keep.
Friction: none
Disk freed: target/i4282 probes removed; target/nikaia-project-tests 427M, / 51G free, no new cache entry over 100 MB
Reviewed: 5e8e07b1f9bbd52618925733cbe8f25ba7da6bc138379bef486ffe47e00a19f6
Pushed: local 09845a42c2070c9fec77cb4ef23be9b054217d6b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
