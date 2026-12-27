Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_numbers4.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_numbers4.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/hull_of_open_numbers.nika tests/compiler/tests/hull_of_open_numbers.stdout
Commit: A hull built from a list of numbers holds the list's open number
Body: `let n = SharedMut([5, 6])` (also Shared/Locked, and `SharedMut(v)` of an open list) now records the list's open number as the let's open element (check_core_stmt: check_core_stmt_a_hull_of_an_unknown_list; a literal walked in place goes to open_literal_lists, since the let holds the hull type), and open_list_of (check_numbers4) follows `n.get()` of a SharedMut/Locked to it, so `n.get()[1]`, `let g = n.get(); g[0]` and `let x: u8 = b.get()[0]` are typed by their uses instead of NK1245.
Fixes: #2689
Tests: new tests/compiler/tests/hull_of_open_numbers passes --both-settings, fails on unfixed $NIKAIA_OLD (dd6d1e5ea) with NK1245 on all five reads; filters open_number 11, seen 10, lock 43 passed; shared 23 passed, 1 failed (drive_merge_shared_checkout, also fails on unfixed $NIKAIA_OLD, so it is red on develop); lower-std fixpoint stable; cargo fmt, clippy -D warnings, pre-push green
Gate: green
Deviation: the issue's `let n = Shared([5, 6]); n[1]` probe now passes the check but rustc refuses it (emitter defect below), so the test covers SharedMut, not Shared indexing
Found: indexing a Shared directly fails at rustc: `fn main() throws { let s: Shared[Vec[i64]] = Shared([7, 8]); println(f"{s[1]}") }` gives NK1343 "the trait bound `Shared[List<i64>]: Get<_>` is not satisfied" (untyped `Shared([7, 8])` gives `Shared[List<{integer}>]: Get<{integer}>`); it should print 8, since a Shared hands out its value read-only (the checker accepts `s[1]`); suspected emit_core_reads.nika index read (~line 671, writes `nikaia_std::index::get(&s, 1)` with no deref through the Shared), settled by reading the emitted Rust of that probe
Found: a generic struct field holding a list written in numbers is not typed by its uses: `struct W[T] { x: T }` with `fn main() throws { let w = W { x: [5, 6] }; println(f"{w.x[1]}") }` gives NK1245 today, should print 6 by ADR-285 D1 (an open number is typed by its uses, as `let v = [5, 6]; v[1]` is); cause suspected in check_core_stmt open-element tracking (only lets of a list or hull of a list record open_elements), settled by tracing open_list_of on `Expr::Field`
Needs:
Changelog: Hulls of number lists are typed by their uses: `let n = SharedMut([5, 6]); n.get()[1]` and the same for Locked, or a hull of an open list variable, no longer refuse with NK1245; the list's open number takes its type from the reads, as a plain list's does (ADR-285 D1).
Issue: wrong I7: the suspected check_crossings_a_call_that_hands_its_number_back is not involved (it covers a bare Ty::Var result; hulls are typed by CheckState::hull), the gap was the let's open-element tracking (check_core_stmt) and open_list_of (check_numbers4)
Friction:
Disk freed: none; target/nikaia-project-tests 556M, / 10G free of 252G (75%), no new cache entry over 100 MB
Reviewed: 46fe94842960b4c56beb8f86ed7dbba585af3c3a8e8bab4b0f9bf983de035d61
Pushed: local d46319b59a3428e51cf69e04684944a1ac0d3dd9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-30: accepted; the Shared indexing deviation is an emitter defect outside this issue, filed by the driver as #2965 (the generic-field gap as #2966); the SharedMut/Locked tests cover the fix.
