Result: done
Files: crates/nikaia-std/src/task/gate.rs crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/an_early_failure_waits_for_the_tasks_still_running.nika tests/compiler/tests/an_early_failure_waits_for_the_tasks_still_running.stdout
Commit: A failure leaving a group early at a join waits for the group's tasks still running (ADR-async-v7 D21)
Body: emit_async_joined_waited (emit_core_args.nika) wraps a gated join's result in `Waiting::settled(..)`, which on Err pumps the gate until no member task is queued or running, so a task still at its pause ends and hands its failure to the group as `and then:` instead of being dropped with its Rest at the `?` exit. Rust added (std runtime primitive, for #557 / #125): `Waiting::settled` in task/gate.rs.
Fixes: #2981
Tests: new tests/compiler/tests/an_early_failure_waits_for_the_tasks_still_running (tuple-let, two lets, reversed lets) FAILED on the unfixed binary (cad2a03e3704), passes --both-settings; issue probe prints "and then: b is broken"; --filter async 201 passed; async_operands_keep_every_failure and a_group_catch_prints_the_full_form_with_what_joined green --both-settings; clippy clean; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: a failure at a plain main-line call in a group does not wait for a statement task still running (D21): `fn pair() -> String throws { async { async load_later("b", 50); let x = load_later("a", 1); println(x) }; return "" }` (load_later sleeps `wait` ms then throws Missing for "a", Broken for "b"; main prints `pair() catch { error.full() }`) prints only "a is missing / raised at load_later", should add "and then: b is broken" per ADR-async-v7 D21 "Early exit waits; it does not cancel"; suspected emit_async_pause in emit_core_args.nika (`.on_line(&waiting).await?` takes `?` without `settled`), settled by wrapping it as the joins now are; a sync `?` call or a `throw` in a group body likely leaves the same way (not run)
Needs: none
Changelog: An early failure in a task group now waits for the group's tasks still running | A task group left early by a failing join (`let (x, y) = (async a(), async b())`, or bound tasks read in turn) now lets the tasks still running end first, and their failures are attached to the error with `and then:`, as ADR-async-v7 D21 says; before, a task still at its pause was cancelled and its failure lost.
Issue: complete
Owner: none
Comment: none
Friction: a `tail -f` loop to wait for a background build timed out and had to be killed; the background task's own wake-up was the right way
Disk freed: none (cache 2.2G, / 5.0G free of 252G, no new entry over 100 MB)
Reviewed: cdf9f3ad6f36e1fe90422c903696eeed69ed6cdb0322378ed0d45d13c37d526b
Pushed: local 3da681b67aec0b94b469fb58d8ae5f9608606dbc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
