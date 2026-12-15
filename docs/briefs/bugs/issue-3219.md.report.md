Result: done
Files: crates/nikaia-std/src/compiler/order.nika crates/nikaia-std/src/compiler/check_walks.nika crates/nikaia-std/src/compiler/lowered/order.rs crates/nikaia-std/src/compiler/lowered/check_walks.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/async_typed_method_touches_nk2127.nika tests/compiler/tests/async_typed_method_touches_nk2127.stdout tests/compiler/tests/async_typed_method_touches_nk2127.stderr tests/compiler/tests/async_conflict_two_push_to_names.stderr tests/compiler/tests/async_one_task_changes_what_one_reads.stderr tests/compiler/tests/async_outer_write_a_push.stderr tests/compiler/tests/async_two_tasks_change_one_binding.stderr
Commit: NK2127: a method called beside a task on a binding of a std type is that type's entry, not every entry of its name
Body: Probe `fn main() throws { let mut names: Vec[String] = []; async fn { names.push("a") }; println(f"{names.len()}") }` gave, besides NK2107, "warning[NK2127]: ... what `len` touches isn't known" on develop 902247230; now only NK2107. Cause traced as the issue said: order.nika reaches_nothing took every `::len` entry of the ledgers by name, cli::Args::len touches `args read`. Fix: reduce_method keeps the receiver binding with each method; check_walks_typed hands accounted_beside each mentioned binding's std type (state.lookup, Ty::Named; program types and type parameters left out), and reaches_nothing uses `std`'s `Owner::method` entry where it exists, the by-name rule (D4) otherwise. The Rust-called `accounted` passes an empty map, unchanged. Four async tests lose the false warning from their .stderr.
Fixes: #3219
Tests: new async_typed_method_touches_nk2127 (Vec::len beside a task: no warning; cli::Args::len: still NK2127) FAILED on $NIKAIA_OLD, passes now; `nikaia test --both-settings --filter async_` in tests/compiler 217 passed; four .stderr re-recorded (only the false NK2127 block removed); clippy --all-targets clean; lower-std fixpoint (second build a no-op)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK2127 no longer warns on a `std` method that touches nothing (`names.len()` on a `Vec`) because another type's method of that name (`cli::Args::len`) touches something: a method called on a binding of a `std` type is looked up as that type's entry
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: 0 B (cache 1.3G, disk 7.1G free, no new entry over 100 MB)
Reviewed: 9c90221b9ed87b149b1e9859d006a546d2e0f52006b77d7cf86c165455e7231b
Pushed: local f47128f38db7e313ed5049bd6f892069db25d4fa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
