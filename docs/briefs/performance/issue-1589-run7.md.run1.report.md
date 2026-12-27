Result: partial
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/index.rs crates/unsafe/task-block/src/text.rs tests/compiler/tests/a_given_cut_is_shrunk_where_it_leaves.nika tests/compiler/tests/a_given_cut_is_shrunk_where_it_leaves.stdout
Commit: A given cut is shrunk where its text leaves the function, not where it is cut
Body: ADR-text-reuse-1 D2 shrink: a name made by a giving cut's let (facts.given_names) is wrapped in index::shrunk where it leaves (return, tail value, push argument, field store: facts.shrunk_leaves, check_function_shrunk_leaves); a local is not shrunk. Rust added: index::shrunk and task-block Text::shrink_to_fit. Measured on 10^5 lines of 207 bytes, each keeping a 6-byte tail (memcheck, massif, callgrind): peak heap 44.6 MB -> 6.8 MB, allocs 300,061 -> 400,062, Ir 693 M -> 836 M. Hand-written Rust with drain+shrink: 400,031 allocs, peak 3.7 MB, 173 M Ir; most of the Ir gap is the debug run bundle's task_block tally/current thread-locals, not the cut.
Part: #1589
Pushed: local 8f001631
Tests: new test a_given_cut_is_shrunk_where_it_leaves passes with --both-settings and failed on the binary before the fix; tests/compiler filters cut 21, trim 4, given 39, changed 29, replace 7, text_ 140, all pass; task-block unit tests 21 pass; clippy, fmt and pre-push green
Gate: green
Deviation: none
Found: none
Needs: #2278
Changelog: A text cut from a longer one and returned, pushed or stored gives back the unused part of its buffer when it keeps under half of it
Issue: ok against docs/issues.md; its note that `all.push(line[m + 1..])` "is NK1102 today" is stale: on 8f001631 it lowers to `Vec<&str>` with the caller's `__keep.put_viewed(line)` tether. Left: D2 for that push (the text tiers have to pick an owned element tier when a cut of a dying local goes into the caller's list, then give the buffer), and D5 (ledger and LSP hint), which waits for decision #2278
Friction: none
Disk freed: target/nikaia-project-tests 1.9G, / 12G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2278
