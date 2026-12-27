Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/emit_core_wide.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/emit_core_wide.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/wide_a_method_after_a_safe_reach.nika tests/compiler/tests/wide_a_method_after_a_safe_reach.stdout
Commit: A Wide[T] method after ?. is the Wide's own operation on the value reached
Body: Probe `fn main() throws { let a: i64 = 3; println(Wide::of(a).add(Wide::of(a))?.narrow() ?? 0) }` gave NK1343 (rustc: no method `narrow` for `&i128`), now prints 6 (Part I 2.2: add gives Wide[T]?, narrow gives T?). Cause, traced, in two places: check_core_a_safe_call (check_core_call_on.nika), the checker's `?.` path over a T?, never called wide_method, so no wide_calls entry was recorded for the SafeMethod node and the open ledger types (halves, abs) stayed open; and emit_core_safe_method (emit_core_places.nika) never asked emit_wide_call. Fix: check_core_a_safe_call takes the whole call and runs wide_method on the inner type; emit_core_safe_method now takes the node and calls the new emit_wide_reached (emit_core_wide.nika), which binds `__wide` from `__nikaia_it` through `Borrow` (the reach binds the value or, when lent, a reference) and writes the operation; that operation is split out of emit_wide_call as emit_wide_operation, so both paths share it.
Fixes: #2936
Pushed: local 60cd3f4fc656e7447672536c160df1aee3418abb
Tests: new tests/compiler/tests/wide_a_method_after_a_safe_reach (chained call, a name, a list read, null, add/sub/mul/neg/sign/narrow, Wide[i32]) failed on $NIKAIA_OLD (NK1343 on each line) and passes --both-settings; --filter wide_ 20/20, --filter safe 9/9, --filter reach 30/30 (3 "settings disagree" in the parallel run: a_callees_return_found_in_a_later_round_reaches_its_caller, a_range_end_divided_is_read_where_the_loop_is_reached, a_summary_reaches_a_method_on_any_receiver; each passed alone on the new binary, none uses Wide or ?.); lower-std fixpoint (lowered.rs digest stable over a second build); cargo clippy --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method of Wide[T] after `?.` (`w?.narrow()`, `a.add(b)?.narrow()`) runs the Wide's operation on the value reached instead of failing in rustc (NK1343).
Issue: wrong I7: the issue suspected only the emitter; the checker's ?. path (check_core_a_safe_call) also recorded no wide_calls, and both needed the fix
Owner: none
Comment: none
Friction: three reach tests flaked as "settings disagree" in a parallel --both-settings run and passed alone
Disk freed: none (cache 2.2G, disk 5.3G free, no new entry over 100 MB)
Reviewed: 2c312eb0259b25f47086fbb57f2bbe5cf9e640d25a5fa4c2b1e5253fe6d18570
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
