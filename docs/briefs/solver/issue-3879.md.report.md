Result: done
Files: tests/compiler/tests/a_coalesce_on_a_proved_index_of_optional_maps_borrows_the_element.nika tests/compiler/tests/a_coalesce_on_a_proved_index_of_optional_maps_borrows_the_element.stdout
Commit: A ?? on a proved index of a list of optional maps borrows the element: pinned by a test program
Body: The E0507 does not reproduce on HEAD 3e123019a, which already merges origin/develop with queue/solver (1a55f2868), queue/async, queue/safety and earlier queue/bugs and queue/performance merges. There bounds_derived.rs:247 is `match unsafe { proven::read(&reports, k) }.as_ref()`. `nikaia lower-std` reports both trees unchanged (fixpoint), and the compiler built from it builds. The 8 commits of queue/bugs and queue/performance not yet in HEAD change no checker or `??` emission (emit_stmt's compound write to a mut parameter, prover_walk, commit.nika, ledgers, benches). So no compiler change was needed. The `*proven::read` the issue quotes is what the coalesce emitter (emit_core_coalesce, emit_core_flow.nika) writes when the `??` is missing from the checker's lent_coalesces. Most likely, at the integration a binary built from one side's lowered checker lowered the other side's sources, before the fixpoint. The new test pins the issue's shape (guarded index, jumping fallback, read-only use): proven::read with .as_ref(), printing 4 and 3.
Fixes: #3879
Tests: new test passes with nikaia test --both-settings --project tests/compiler --filter a_coalesce_on_a_proved_index_of_optional_maps; its lowering checked by nikaia lower: proven::read(...).as_ref(); it was not run against an unfixed compiler, since nothing was fixed and it passes on $NIKAIA_OLD (HEAD) too; pre-push green
Gate: green
Deviation: To build 2 (fix the emission) not built: on HEAD the emission already borrows (.as_ref()), and the E0507 did not reproduce on the merged tree
Found: `pub fn taken(plain: ref Vec[Vec[i64]]) -> i64 sync { let mut v = plain[0]; v.push(3); return v.len() }` with `fn main() throws { println(taken([[1, 2]])) }` passes the checker (only the warning "Variable does not need to be mutable") and stops at NK1343 (rustc: cannot borrow as mutable; it lowers to `let mut v = (&plain[0])`). The same with `let mut report = reports[k] ?? { break }` over `reports: ref Vec[collections::BTreeMap[String, Vec[String]]?]` followed by `report.insert("z", [])` gives NK1343 "cannot move out of a shared reference" (`match *(&reports[k])`, and `match *proven::read(..)` where k is proved), and so does `?? collections::BTreeMap()`. With `mut plain: Vec[Vec[i64]]` it writes through and prints 3. ADR-views-v5 D18 makes `let mut` of an element a view of the place, which a read-only parameter cannot be changed through, so the checker should refuse it. Suspected: the checker's mutation check for `let mut` views of a non-`mut` place (check_access.nika), not traced
Needs: none
Changelog: none
Issue: wrong I7: the E0507 does not reproduce on HEAD, which holds develop with queue/solver, queue/async and queue/safety merged, and lower-std is at its fixpoint there; the probe named only a merge recipe, with no commit of the tree that failed
Friction: scripts/probe.nika --file refuses a path outside the working directory (the scratchpad), so probes ran with nikaia run in the scratchpad directly
Disk freed: none (target/nikaia-project-tests 1.8G, / 13G free, no new cache entry over 100 MB)
Reviewed: 71b338c6906f0fb6a50554f3a0c6749180dcca44cf6af9337fa20517a36ac708
Pushed: local bc8924b9789ed2064fc998037b7f32de882ff0a0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
