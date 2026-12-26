1. Most turns went on the off-path NK1343 (`let mut b = b;` after a part was taken): about five probe rounds to reduce it, then a second build cycle. Next was a test run that tested nothing.
2. Looked up: how a typed `let` reaches `collect_by_use` (`check_core_literal_by_use` in `check_core_leaves.nika`, `collect_by_use` in `check_numbers2.nika`), `check_core_stmt_assign` in `check_core_stmt.nika`, and ADR-collections-v4 D35.
3. Ran: two build cycles with `lower-std`, the `collect`/`_assigned` tests (54 ok), 21 rebind tests, clippy twice, pre-push twice (expectations 994 green), fails-before on `$NIKAIA_OLD`. Wasted: two `nikaia test ... --skip` calls. `nikaia test` has no `--skip`, and my `grep` hid the error the first time.
4. In `builder.md`, say beside `--skip` that it belongs to `cargo test ... --test it` only, and that a filtered test run counts only when its `test result:` line shows.
5. The issue:
   - `wrong I5`: its probe used a `Vec` field, which already works on a local and on `self`; NK1105 needs a set, map, `String` or `C[T]?` target.
   - `knowledge: Core | A typed place's expected type reaches a literal or a collect through check_core_literal_by_use (check_core_leaves.nika), and an assignment does not call it but asks text_literal and collect_by_use itself.`
6. Traps:
   - Fact: Core | `nikaia test` takes `--filter` (repeatable) but no `--skip`, and a `grep` on its output hides the refusal, so look for the `test result:` line.
   - Fact: Probes | A probe of `collect()` into a declared place needs a `HashSet`, map or `String` target, since a `Vec` target passes without the place's type being used.
   - Fact: Lowering | `let mut b = b;` in lowered Rust comes from `view_list_rebinds` (`check_core_view_list_rebound` in `check_core_stmt.nika`), not from the statement beside it.
7. Fact: none
