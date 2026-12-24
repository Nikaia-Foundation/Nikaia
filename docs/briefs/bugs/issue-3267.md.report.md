Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/task.rs crates/nikaia-std/src/task/gate.rs tests/compiler/tests/a_failing_main_line_call_waits_for_the_tasks_still_running.nika tests/compiler/tests/a_failing_main_line_call_waits_for_the_tasks_still_running.stdout
Commit: A failure at a paused main-line call in a group waits for the group's tasks still running
Body: Each paused main-line call site in a gated group (emit_core_calls.nika, five sites; emit_core_reads.nika, two) now writes `.on_line(&line).await.settled_on(&line).await?`, via the new emit_async_settle in emit_core_args.nika. An Err pumps the group until its tasks end and joins their failures with `and then:`. The settle sits at each exit, not around the whole body: Rest locals must outlive it, and a closure wrap drew rustc `__rest_N does not live long enough`. Rust added for #557 / #125: the std runtime primitive trait `SettledOn` in task/gate.rs (a thin wrapper over `Waiting::settled`), re-exported in task.rs and lib.rs.
Fixes: #3267
Tests: new test a_failing_main_line_call_waits_for_the_tasks_still_running (plain and `if`-nested call) passes --both-settings; FAILED on the unfixed binary 40a8407bb (no `and then:`); an_early_failure_waits_for_the_tasks_still_running ok; lower-std fixpoint ok; clippy -D warnings clean; fmt clean; nikaia-std --lib task:: ok (0 tests); pre-push green
Gate: green
Deviation: none
Found: A failure from a plain synchronous throwing call in a group leaves without waiting for the statement tasks still running (ADR-async-v7 D21, "Early exit waits; it does not cancel"). Probe: `fn sync_fail(w: String) -> String throws { if w == "a" { throw LoadError::Missing(w) }; return w }` and `fn sync_call() -> String throws { async { async load_later("b", 50); let x = sync_fail("a"); println(x) }; return "" }`, with `load_later(which, wait)` sleeping `wait` ms and then throwing Missing for "a" and Broken otherwise, and `main` printing `sync_call() catch { error.full() }`. On HEAD plus this fix it prints only `a is missing / raised at sync_fail`; it should also print `and then: b is broken` as the paused shape now does. Cause traced: the sync call's `?` in emit_core_calls.nika (the non-pausing `?` site, around line 1661) gets no `.settled_on(&line).await`. Not fixed here: the same site also emits `?` inside sync closures, where `.await` is not allowed, so it needs an "in async group body" marker on the walk (suspected place: EmitWalk/Flow).
Needs: none
Changelog: Fixed: a failure at a paused main-line call inside an `async { }` group now waits for the group's tasks still running and joins their failures with `and then:` (ADR-async-v7 D21), as a failing join already did.
Issue: meets I1-I13; the suspected cause was right (a `?` after `.on_line(...).await` with no settle), and the probe reproduced it on develop
Owner: none
Comment: #2981 The fix for #3267 covers the second exit path, a paused main-line call's `?`, with `SettledOn::settled_on` over `Waiting::settled`. A sync throwing call's `?` in a group still leaves without settling; it is filed from #3267's report.
Friction: a `throw` directly inside `async { }` is refused ("can't translate `async { … }` yet where it holds a `return` or a pause"), so the probe had to throw from a called function instead
Disk freed: none (target/nikaia-project-tests 2.0G; / 7.8G free of 252G; no new cache entry over 100 MB)
Reviewed: da8f603dd6111bef2be6fc96536a5b281b7a7cd8876b4b19c3b094ccd3209e6c
Pushed: local f775f00ec2b05bd6d023f82fdcf01f18337c8c8e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
