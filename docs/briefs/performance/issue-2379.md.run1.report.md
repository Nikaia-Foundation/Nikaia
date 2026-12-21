Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none run (blocked before the first edit; nothing built)
Gate: green
Deviation: none
Found: Decision gap, no decision yet: ADR-327 D15 gives every task a budget (`std`'s Adaptive admission, `Block::with_budget(program())` in crates/nikaia-std/src/block.rs `for_a_task`), and D9/D10 count what a task holds outside its block against it through `Counting`'s `count()` (crates/unsafe/task-block/src/lib.rs). So "installs Counting only where the closure reaches ... a task budget" covers every program, and option (a) as built would end D9's outside counting for programs with the default admission. No ADR amends D9 for that. Needs one of: (1) "sets a budget" means only an `admission:` strategy the program passes (tests/compiler/tests/a_package_strategy_with_a_small_budget_ends_the_task.nika), and ADR-327 D9 is amended so that outside memory is not counted under `std`'s strategy; or (2) counting stays on wherever a task can start, which leaves (a) almost nothing to save.
Found: Decision gap, no decision yet: without `Counting`, `task_block::take_over(size)` (crates/nikaia-std/src/block.rs:277, run when a value is taken from a channel or a shared value) still adds the value's deep size to `outside`, but the free that should take it off is not counted any more. A long task that receives values would then grow `outside` until `within()` fails, a false `task::OverBudget`. Building option (a) needs a decision on whether `hand_over`, `take_over` and `leftover` turn off together with the allocator, and that is a D9 change. Traced: lib.rs `count`, `take_over`, `Counting::dealloc`.
Found: Issue premise outdated, no decision yet: since #3298 (commit "task-block: the program's allocator takes blocks up to 1 KiB from size classes of its own"), `Counting` wraps `task_block::Classes`, not `System`. "Emit none, so the program runs on the system allocator" (To build 1) would therefore also drop the size classes, which #3298 and decision-2383 (binary-trees) added for speed. The plain variant has to be chosen: `System`, or a non-counting `#[global_allocator]` over `Classes`. The issue's Done when ("instruction count equal to the system allocator's") has to be restated against that choice.
Needs: supervisor decision: (i) what "sets a budget" means given ADR-327 D15, and the amendment to D9 that follows; (ii) what happens to the `take_over`/`hand_over`/`leftover` accounting without `Counting`; (iii) `System` or plain `Classes` as the non-counting allocator, and the Done-when figure measured against it
Changelog: none
Issue: wrong I7: the issue assumes the program's allocator is the system allocator plus counting, but since #3298 it is `Classes` plus counting; broke I3: "a task budget" is not defined as something a program's call closure can reach, since every task has one by ADR-327 D15; rules-gap: the decision (option a) does not say how it squares with ADR-327 D9/D10
Owner: none
Comment: #2379 Blocked before building. Every task has a budget by ADR-327 D15, and D9 counts outside memory through Counting. Without Counting, `take_over` still adds to `outside` but frees no longer subtract, which gives a false OverBudget in long receivers. Since #3298, Counting wraps Classes, not System. The decision needs to say what "sets a budget" means, how D9 is amended, and which plain allocator to use.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.4G, / 22G free; no new cache entries)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #4244, #4245, #4246
