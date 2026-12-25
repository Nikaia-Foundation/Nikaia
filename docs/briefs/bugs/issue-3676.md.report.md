Result: done
Files: crates/nikaia-compiler/src/check_walks.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/order.rs crates/nikaia-compiler/src/lowered/touch.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/order.nika crates/nikaia-compiler/src/touch.nika crates/nikaia-compiler/src/ty.nika tests/compiler/tests/known/races_an_update_through_a_callee_commutes.nika tests/compiler/tests/known/races_an_update_through_a_callee_commutes.stdout tests/compiler/tests/races_an_update_through_a_callee_commutes.nika tests/compiler/tests/races_an_update_through_a_callee_commutes.stdout
Commit: A commuting update reached through a callee meets nothing: a ledger says `lock(n) add` (ADR-races-v1 D3)
Body: Cause traced: a callee's lock door was written in its ledger as `lock(n) write` (touch.nika door_at), which drops the update's family, so the caller's task walk (check_walks_values_operations -> accounted_beside -> order.nika) saw a plain write and drew NK2104. Touch.line: bool becomes Touch.how: String (`line`, or the D3 family `add`/`max`/`min`/`insert`, like Reached.how); door_at reads the family with check_walks_update_family (now taking the held type's name, from the parameter's written `SharedMut[T]`), ledger.nika touch_of reads `lock(n) add` back, and in_ledger_order drops any such touch beside a plain write of the same resource. Probe (issue's): `fn count(n: SharedMut[i64]) -> i64 { n.update fn(mut v) { v += 1 }; return 1 }` + two `async(handle) fn { count(n) }` gave NK2104 at 9:11 on ece8d35f5, now prints `2 2`. Still refused (NK2104, checked): callee add vs callee `v = v * 2`, vs callee `get`, vs callee `max`, vs inline `v = v * 2`, vs a callee doing add and `set`; a set `remove` beside a callee's insert. Accepted: insert through a callee, `max` through two calls.
Fixes: #3676
Pushed: local 71eb7d7cb67312245f44f9a541d7ea447a902528
Tests: known test committed first (53880907), refused NK2104 twice on $NIKAIA_OLD (ece8d35f5), passes on the fix and `nikaia test --known` moved it to tests/; `nikaia test --both-settings --filter races_` 21 passed, `--filter async_two_updates` 1 passed; cargo test -p nikaia --lib contracts:: ok; clippy -p nikaia-compiler clean; lower-std fixpoint (second build 0.06 s); pre-push green, expectations green (967 tests); compiler .nika test blocks (touch.nika, only `line: false` -> `how: ""`) left to the suite
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Races: a commuting `update` of a `SharedMut` made inside a called function (`v += k`, `max`, `min`, set `insert`) is no longer refused (NK2104) beside another of its family; a function's ledger says `lock(n) add` (ADR-races-v1 D3).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: 0 (target/nikaia-project-tests 764M, disk 43G free, no new cache entry over 100 MB)
Reviewed: 3ced364a8f2838ad41d043839d113f48c3678869945b78c1ca7eaceb4501bfb0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
