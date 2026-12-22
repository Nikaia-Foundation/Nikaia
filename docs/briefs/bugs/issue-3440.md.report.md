Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_failing_plain_call_in_a_group_waits_for_the_tasks_still_running.nika tests/compiler/tests/a_failing_plain_call_in_a_group_waits_for_the_tasks_still_running.stdout
Commit: A failure of a plain call on a group's main line waits for the group's tasks still running
Body: The issue's probe still failed on HEAD 56fa81666 (prints only `a is missing / raised at sync_fail`). Cause traced as the issue said: the non-pausing `?` sites (emit_core_calls.nika plain call and fallible-call `?`, the method `?`; emit_core_reads.nika the method read `?`) wrote `emit_async_settle` only `if paused`. The guards are dropped, so every failing call on a gated main line writes `.settled_on(&waiting).await?`. The marker the issue asked for is `walk.async_gates` itself: emit_expr.nika now empties it around a lambda's body (`Expr::Closure`), so no `.await` lands in a sync closure and a lambda's failure settles at the call that runs it (`.collect()?`). Emitter-made sync closures were checked: task bodies already clear the gates; the @stream loop's closure falls back to its awaiting path when its body holds `.await`. A `throw` in a group body is refused today ("can't translate `async { … }` yet where it holds a `return`"), so it is not covered. ADR-async-v7 D21.
Fixes: #3440
Pushed: local f086d0bd86530735cbfdfafa739b4a7bf47ba1a1
Tests: new a_failing_plain_call_in_a_group_waits_for_the_tasks_still_running (function, method, failing lambda in map+collect, call in a for loop, caught call) fails on $NIKAIA_OLD (no `and then:` in 4 shapes), passes --both-settings; a_failing_main_line_call_waits..., an_early_failure_waits... green; --filter group/task/async/lambda 52+164+234+92 passed; pre-push green incl. expectations (877); clippy -p nikaia-compiler green; lower-std fixpoint (second build no-op)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a failure of a plain (not pausing) call on an `async { }` group's main line now waits for the group's tasks still running and joins their failures with `and then:` (ADR-async-v7 D21), as a paused call already did.
Issue: complete
Owner: none
Friction: `nikaia fmt` (HEAD's binary too) rewrites about 140 lines of HEAD's unchanged emit_expr.nika (multi-line `if` condition bodies re-indented one tab less), and similarly emit_core_calls/reads/args, so the "fmt every changed .nika" rule could not be followed without a whole-file reformat; edits kept in the file's present style
Disk freed: none (cache 2.0G, disk 5.5G free)
Reviewed: 160251365e2f5d113b42876b309af2f5135785515d6112a233ccce18a8f9ffef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
