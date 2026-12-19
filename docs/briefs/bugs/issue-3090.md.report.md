Result: done
Files: crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/rt_a_pool_task_shares_a_lock_made_of_a_literal.nika tests/compiler/tests/rt_a_pool_task_shares_a_lock_made_of_a_literal.stdout
Commit: A pool task reads a lock made of a number literal at once
Body: The cause was the suspected one: `let c = SharedMut(0)` binds `SharedMut[?]` (`let x: bool = c` says NK1103 `SharedMut[?]`), since a bare number is `Ty::Unknown`, and `check_core_crosses_freely` refuses `?`, so `check_core_task_lends_in` kept the task on the main line. A `let` bound to a `Shared`/`SharedMut`/`Locked` of `?` whose value is a call of one number nothing typed (`number_shaped`: `SharedMut(0)`, `SharedMut(k)` with `let k = 7`) now puts its binding id in `flow.shared_numbers` (check_core_stmt_shares_a_number); `check_core_task_read_type` reads such a binding as holding an `i64` (any number is a word, ADR-285) in `check_core_task_lends_in` and `check_core_task_shares_in`. Probe (issue's snippet, `user-pool = 2`): before `lit: false 3 3`, now `lit: true 3 3`, as `SharedMut(n - n)` gives (ADR-async-v7 D20).
Fixes: #3090
Tests: new tests/compiler/tests/rt_a_pool_task_shares_a_lock_made_of_a_literal (SharedMut(0) and SharedMut(k), at user-pool 1 and 2) passes --both-settings on the new binary and fails on $NIKAIA_OLD (aec3d61ce: `literal: false`, `named: false` at user-pool 2); rt_a_pool_task_shares_a_lock, rt_pool_tasks_share_for_their_run, rt_pool_tasks_borrow_for_a_stretch green; lower-std fixpoint holds (second build's lower-std left every lowered file byte-identical); cargo check -p nikaia-std --features compiler clean; clippy green; pre-push green
Gate: green
Deviation: none
Found: a `Shared` made of a number literal handed to a lent number parameter passes the checker and fails in rustc: `fn peek(c: i64) -> bool {\n\treturn c >= 0\n}\n\nfn main() throws {\n\tlet c = Shared(7)\n\tlet a = peek(c)\n\tprintln(f"{a}")\n}` with `target/fast/nikaia run` (HEAD aec3d61ce plus the fix for #3090) gives NK1343 `Expected type i64, found struct Shared[{integer}]`; it must never reach rustc (the checker's own NK1343 help: "the checker accepted it, and Rust refused the code it became"); suspected: `SharedMut(0)`/`Shared(7)` is typed `Shared[?]` and `?` fits `i64` in the argument check (check_core_call / the fit of `Ty::Unknown`), settle by checking `let c = Shared(n)` (typed) which draws NK1102 instead
Found: a `Shared[i64]` handed to a lent `i64` parameter is refused, against Part I 6.2 ("A lent parameter handed a shared value is a view of the value inside it", `serve(db)` example): `fn peek(c: i64) -> bool {\n\treturn c >= 0\n}\n\nfn go(n: i64) -> String throws {\n\tlet c = Shared(n)\n\tlet a = peek(c)\n\treturn f"{a} {c}"\n}\n\nfn main() throws {\n\tprintln(go(3))\n}` with `target/fast/nikaia run` gives NK1102 "`peek` expects `c` to be `i64`, but you're passing `Shared[i64]`"; it should print `true 3`; cause unknown (suspected: the argument fit in check_core_call has no Shared-to-inner-view rule for a number content)
Needs: none
Changelog: A pool task reads a lock made of a number literal - a never-pausing task reading a `SharedMut(0)` (or a `Shared`/`Locked` of a number nothing typed) runs on the pool as one reading a typed number does (ADR-async-v7 D20, ADR-285, #3090)
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 2.7G kept, / 9.5G free; no new entry over 100 MB)
Reviewed: b3a7f4743f75279de5ead1803c3120353e452556c105ddb1a2e9e224c009a952
Pushed: local a6f46f2257ab24e09a4d8149fac0e70cd224eca2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
