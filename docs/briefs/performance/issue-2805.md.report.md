Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_lia.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/lowered/parser_grammar.rs crates/nikaia-std/src/compiler/lowered/spelling.rs tests/compiler/tests/a_list_made_with_room_that_stays_is_placed_in_the_block.nika tests/compiler/tests/a_list_made_with_room_that_stays_is_placed_in_the_block.stdout packages/logic/nikaia.contracts
Commit: a list made by Vec() or Vec(capacity: n) that stays in its task is built in the task's block
Body: check_core_place_in_block now places a `let` bound to `Vec()` or `Vec(capacity: n)` by the same rule as `[]` (ADR-327 D9), keyed by the `Vec` it calls, as `String()` is; emit_call writes it as nikaia_std::block::list(Place::Block), or List::with_capacity_in(count::of(n), Place::Block) through emit_call_room's `::new_in` branch. A returned one stays Vec::with_capacity. No runtime change (task_block's List::with_capacity_in existed). BigInt::to_text sizes chunks up front. lower-std placed four more std lists: spelling's d, parser_grammar's parts, sv_simplex's came_end/left_end/changed/made, logic_lia's counterparts.
Fixes: #2805
Tests: new a_list_made_with_room_that_stays_is_placed_in_the_block failed on $NIKAIA_OLD (room in the block: 0, no room, in the block: 0) and passes now; --both-settings green: it, room_held_ahead_by_the_constructor, perf_bigint_spigot, perf_bigint_sized, a_list_that_leaves_its_task_is_built_outside_its_block, a_list_of_open_numbers_is_placed_in_the_block, a_list_made_with_room_ahead_starts_empty_for_the_bounds, fix_writes_room_ahead; packages/logic 54 passed; cargo fmt, clippy -D warnings, pre-push green; lower-std fixpoint after the second build.
Gate: green
Deviation: to_text's room is `n + n / 64 + 1` rather than the issue's `self.digits.len() + 1`: a 64-bit digit is 19.27 decimal places and a chunk 19, so n + 1 runs short from 64 digits up.
Found: none
Needs: none
Changelog: A list made by `Vec()` or `Vec(capacity: n)` that never leaves its task is now built in the task's block, as `[]` already was, with its room held ahead (ADR-327 D9); one that can leave stays on the heap. `BigInt::to_text` sizes its chunk list up front.
Issue: complete
Comment: #2795 Fact: Measuring | perf_bigint_spigot (300 digits, opt-level 3, no LTO, callgrind, io-method blocking), 2026-11-23: 32,870,540 Ir at c60847ba5 vs 32,872,895 with the #2805 fix; the program's own functions match, and the +2,355 is libc startup (sscanf in pthread_getattr_np, tunables). The spigot never calls to_text, so the fix does not change its cost.
Friction: `join` on PATH is the repo's benches/overlap binary, which panicked on a shell `join` call; `nikaia build` has no --release flag, and a default build is unoptimised until the manifest has [build.x86_64-linux] opt-level = 3.
Disk freed: scratch spigot targets; target/nikaia-project-tests 1.8G, / 11G free, no new cache entry over 100 MB
Reviewed: 5f47401db57fa2d72b37910f14ba3996fd5ef6db180ab53582b5f48ba0d1560b
Pushed: local db4d3d26a779596443809ae73cd468ff95419662
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-23: accepted. n + n / 64 + 1 is the right bound (a 64-bit digit is more than 19 decimal places), the issue's n + 1 was short.
