Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/walk_taken_beside_a_number_read_after.nika tests/compiler/tests/known/walk_taken_beside_a_number_read_after.stdout tests/compiler/tests/walk_taken_beside_a_number_read_after.nika tests/compiler/tests/walk_taken_beside_a_number_read_after.stdout
Commit: A `for` at a list's last use takes the elements beside a number filled from the list and read after it (ADR-views-v5 D34)
Body: `a_list_viewed_after` (check_takes.nika) marked a walk `viewed` when any name filled from the list before the `for` was read after it, by the words alone, so `let c = count(found)` (an i64) kept `for each in found` lending and `shapes.insert(each.key, ..)` drew NK2106. It now also hands the names it found (`CheckLastWalk.viewers`); the checker's non-text branch (`check_core_stmt_viewed_after`, check_core_stmt.nika) leaves out a name whose bound type is a number, bool, char or a tuple, nullable or array of them (`check_core_stmt_holds_no_view`), which cannot view the list. The text branch (`a_taking_text_walk`, shared with text_tiers) is unchanged. Probe: the issue's program printed NK2106 on HEAD, prints 2 now; `let c: i64` and `let c = (found.len(), found[0].n)` print 2 and 3; `let c = first(found)` (a view of an element) still draws NK2106, as D34 wants. No tool file lowers differently (only the two changed files' lowered output moved).
Fixes: #4364
Tests: walk_taken_beside_a_number_read_after (known defect committed first, NK2106 on $NIKAIA_OLD, moved into tests/ by `nikaia test --known`) and the 23 tests naming D34/#3692/#3769/#3800/#3811/#3827 pass --both-settings; lower-std fixpoint unchanged; build and clippy -D warnings clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `for` at a list's last use takes its elements when the only name filled from the list and read after the loop is a number, bool, char or a tuple of them (ADR-views-v5 D34, #4364).
Issue: wrong I7: the suspected cause check_core_stmt_bound_as_walked was not it (giving the binding the type i64 explicitly still failed); the cause was a_list_viewed_after in check_takes.nika, which counts any filled name read after the loop without its type
Comment: #4183 The blocking defect #4364 (a `for` lent beside a number read after it) is fixed locally, Fixes #4364 on its commit.
Friction: none
Disk freed: none (cache target/nikaia-project-tests 3.8G, disk 16G free of 252G, no new entry over 100 MB)
Reviewed: a4d27f5ed1ca7fac9ba472fe49d5e71ffe6bd8b463ea1d75cd9982ac4420618a
Pushed: local 585f4e8d3f3efef5bdadd61f6440cf67fe88d73f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
