1. **Most time:** three compiler cycles. The first `lower-std` took 6m8s (2026-12-25). Its build failed on a lowering defect in `??`, and I ran the whole probe matrix on the stale binary before noticing. The second showed a returned local reaching rustc (NK1343), which forced the third.
2. **Looked up:** where a struct field is lent (`check_core_places.nika`), the emitter's side of it (`lent_reads`, `lent_fields`), the walk of changes (`vc_lent_parts`), and which locals move into the caller's keep (`untethered_struct`).
3. **Checks:** about 50 probe shapes old against new (most useful), the known defect, 1953 `tests/compiler` tests at both settings, 392 `it` tests, clippy, pre-push. Wasted: the matrix on the stale binary, and a second `it` run plus a second clippy run because my greps hid the results.
4. **One change:** the cycle in builder.md should stop when `cargo build` fails, so that no `lower-std` or probe runs on the old binary.
5. **Issue:**
   - `broke I7`: the cause was unknown and only the `if` was run; `match`, a block, `null`, `ref T?`, a generic field and a `let` failed too.
   - `knowledge: Lowering and lower-std | A struct handed back that views the function's own values has each moved into the caller's keep by untethered_struct in buffers.nika.`
6. **Traps:**
   - Fact: Lowering and lower-std | `facts.declared` holds the binding id of every name read, so comparing it with `binding_id(name)` after a block shows whether the block shadowed the name.
   - Fact: Every run | `nikaia fmt` on `check_core_stmt.nika` or `emit_core_flow.nika` also reformats old code (560 diff lines in the latter), so put HEAD's text back around your own hunks.
   - Fact: Every run | Filter `it` output with `^test result:`, since `test result` also matches the module `result_source`.
7. **Same area (views):**
   - Fact: Keeps and views | A choice is lent arm by arm by `lent_choice_viewed` (`check_arm_leaves.nika`), and `vc_lent_ways` (`view_changes.nika`) watches each arm (17630f76, 2026-12-25).
   - Fact: Keeps and views | Views kept through `with` or in a variant are not watched for changes, so a change there is NK1343 (probed on the build of 17630f76, 2026-12-25).
   - Fact: Keeps and views | The effect of 17630f76 on the compiler's instruction count was not measured (2026-12-25).
