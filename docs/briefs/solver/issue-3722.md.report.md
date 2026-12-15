Result: done
Files: crates/nikaia-compiler/src/wait_order.nika crates/nikaia-compiler/src/lowered/wait_order.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The wait-order check keeps one list per kind of data and carries a wait's text on its edge, so 20 of its 25 unproved indexes go
Body: wait_order.nika (c70bb3d39) indexed its lists with ids kept in other lists. Now: names and the ends they are bound to are one list of WaitOrderName, a race's span and its number of arms are one list of WaitOrderRace, wait_order_task returns the node of the task's end, and an async group keeps the tasks it started, not their ids. Each edge carries its waiting task's name, the wait's label and span, and the name of the end it holds, so the cycle comes back as edges and the NK2720/NK2722 messages read no ids. The channel sites counted for "merge the channels" come from the waited node's `data:`/`space:` site, the same set as before. Two loops lost a counter the prover could not bound: the lookup loop gains `at > 0`, and the loop over a task's events runs over all events, since only those after the task's start carry its id. wait_order_visit skips an edge whose end is not among the nodes (it always is). Measured with `lower-std --bounds --asserts` + `scripts/proved.nika` on the same tree before and after: wait_order.nika went from 71 indexes, 46 proved, and 19 operations, 16 proved, to 50 indexes, 45 proved, and 17 operations, 15 proved. The package went from 4363/5344 (81.64 %) to 4362/5323 (81.95 %), with 2300 left at run time before and 2279 after. Left: four `walk.ends[id]` with an id read from a name binding, `walk.tasks[wait.task]` and `walk.groups += 1 / -= 1`.
Fixes: #3722
Pushed: local cd87a352cdf5de91daa5f9ec8502f0444030e9e9
Tests: the 25 tests c70bb3d39 added or changed, plus the 10 that expect NK2720/NK2722 (`nikaia test --both-settings --project tests/compiler --filter ...`): all pass. `lower-std` fixpoint holds (a second run left lowered/ unchanged). pre-push green (expectations: 875 tests). No clippy: no hand-written Rust changed. No fails-before run: no behaviour changed, so there is no new test.
Gate: green
Deviation: 49058cc45's runtime files (runtime/paths.nika tree_size, runtime/time_spans.nika utc_text) are not built on: `scripts/proved.nika` counts only the compiler package, so they do not enter the index figure, and tree_size has no index while utc_text's arithmetic is on an outside clock value.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the figure was already back at HEAD 530c3aa0b (4363/5344, 81.64 % by `lower-std --bounds --asserts` and `proved.nika`, after later prover work), and the second commit's runtime files are not in the figure at all; only wait_order.nika's 25 unproved indexes and 3 unproved operations were the issue's real content
Friction: `nikaia check FILE` on a compiler file checks the whole package and ran past 10 minutes in the background, longer than a whole `lower-std --bounds` (5 min).
Disk freed: target/i3722 (bounds reports, a few MB); cache target/nikaia-project-tests 1.8G, disk 14G free, no new cache entry over 100 MB
Reviewed: 43a7e2fc7f99d599a88220722895c0905a5051657c87465734360bc34bacdd58
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
