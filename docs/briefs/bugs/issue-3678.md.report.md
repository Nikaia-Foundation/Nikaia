Result: partial
Files: crates/nikaia-compiler/src/check_walks.nika crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_any_order_lock_written_through_a_callee_meets_nothing.nika tests/compiler/tests/an_any_order_lock_written_through_a_callee_meets_nothing.stdout tests/compiler/tests/known/an_any_order_lock_written_through_a_callee_meets_nothing.nika tests/compiler/tests/known/an_any_order_lock_written_through_a_callee_meets_nothing.stdout
Commit: NK2104: keep SharedMut::any_order where a callee writes the lock it is handed (ADR-races-v1 D4)
Part: #3678
Reviewed: bc4ca609597e0c57d0b6d457debaaeb76de08f2ab5cb3922f40b092f3a60fe94
Pushed: local 2bab6a91f312ee1add7bcb9c9a95101d3cbabe5d
Body: The issue's NK2104 is ADR-races-v1 D3 as written: two `set`s on one plain `SharedMut`, `set(v; after: seen)` among them (ADR-281 D26 defines it as an `update` whose lambda is no commuting family), meet ("Any other update, any `set` ... meets as before"). The detached twin passes only because `async(detached)` tasks are free tasks (ADR-async-v7 D13) that NK2104 does not check against each other: `store` with a plain `list.set([value])` and two `async(detached)` tasks checks clean too. D4's way out (`SharedMut::any_order`) was lost where a callee writes the lock it is handed: `check_walks_mark_any_order` now marks lock writes from a callee's ledger (and from a std door with options) on an `any_order` binding, as `check_walks_door_on` marks direct doors. Test tests/compiler/tests/an_any_order_lock_written_through_a_callee_meets_nothing.nika was committed as a known defect (commit "Known defect: SharedMut::any_order is lost where a callee writes the lock it is handed"), failed there with NK2104 at both task pairs, and was moved by `nikaia test --known`.
Tests: issue probe still draws NK2104 (by ADR-races-v1 D3); new test passes; --both-settings --filter any_order 4, lock 93, race 61, set_after 6, commut 1, all passed; pre-push green, expectations green (984 tests); clippy -p nikaia-compiler clean; second lower-std left lowered/ unchanged.
Gate: green
Deviation: The issue's own fix (accepting two `set(...; after:)` on a plain `SharedMut` from two `async(handle)` tasks) is not built: ADR-races-v1 D3 refuses it, and the supervisor's comment rests on the detached twin, which shows nothing because NK2104 does not check detached tasks.
Found: none
Needs: supervisor decision: should `set(v; after: seen)` beside another `set(...; after:)` on one plain `SharedMut` be order-free (a new ADR-races-v1 family, which changes D3's "any `set` meets as before"), or is it by design with `SharedMut::any_order` (D4) as the program's way, closing #3678? Probe: `fn store(list: SharedMut[Vec[i64]], value: i64) -> i64 { list.set([value]; after: [0]) catch { return 0 }; return 1 }` with two `async(handle) fn { store(list, N) }` draws NK2104 "Both reach the lock `list`, and one writes it."; with `SharedMut::any_order([0])` it now prints 1.
Changelog: NK2104 keeps `SharedMut::any_order` (ADR-races-v1 D4) where a function the task calls writes the lock it is handed: two tasks that store into such a value through a helper are no longer refused.
Issue: wrong I5: the Found's premise "the same program with async(detached) passes" is no evidence that set-after is order-free, since detached tasks are not checked by NK2104 at all (a plain `set` passes there too); ADR-races-v1 D3 refuses the handle form by design, so the expected output needs a decision, not a fix
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, / 18G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9

Supervisor: 2026-12-21: accepted (the Needs is decided by ADR-races-v1 D3: set-after is a compare-and-set whose winner depends on order, so it meets by design and D4 any_order is the way, which this commit makes work through a callee; #3678 closed; the detached gap is filed as #4479)
