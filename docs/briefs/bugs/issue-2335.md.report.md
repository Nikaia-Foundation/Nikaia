Result: done
Files: crates/nikaia-std/src/compiler/check_types.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_types.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/an_element_walked_from_a_seen_list_keeps_its_stamp.nika tests/compiler/tests/an_element_walked_from_a_seen_list_keeps_its_stamp.stderr
Commit: A `for` over a list read from a lock keeps the stamp on each element (ADR-281 D22, D23)
Body: Traced cause: `elements_walked` (check_types.nika) was handed `Seen[Vec[i64]]`, matched no walkable shape and typed `x` `Unknown`, so the stamp was lost; it now walks the type under the stamp and stamps each binding (`stamped_if`), and the tuple-pattern check in `check_core_stmt_for` reads `over.unseen()`. Probe `for x in order.get() { n.set(x) }` exited 0 on HEAD ee86c663f and now draws NK2205 (D25 first shape), as do `for (a, b) in order.get() { n.set(b) }` and the direct `let v = order.get(); n.set(v[0])`; a loop that only sums the elements still runs (prints 15).
Fixes: #2335
Pushed: local 3cb5cde25adc334ce3d3c555a82a0f0fef321ed1
Tests: new an_element_walked_from_a_seen_list_keeps_its_stamp failed on $NIKAIA_OLD (ee86c663f, exit 0, no NK2205) and passes --both-settings; tests/compiler filters seen (10), lock (41), for_ (55), stamp, shared, access, update green; it::examples 8 green; hello-http checks; lower-std fixpoint (2nd build no-op); clippy nikaia-std --features compiler green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `for` over a value read from a lock (`for x in order.get()`) now keeps the stamp on each element, so `n.set(x)` is NK2205 as ADR-281 D23 says
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (test cache 1.5G, 7.2G free on /, no new entry over 100 MB)
Reviewed: 658a82b9de4b0513a13a87a702a4ccdb56e58206da67c855fa10c03918a253d7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
