Result: done
Files: crates/nikaia-std/src/compiler/emit_text.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_text.rs crates/nikaia-std/src/par.rs crates/nikaia-std/src/task.nika crates/nikaia-std/src/task.rs crates/nikaia-std/src/task/gate.rs crates/nikaia-std/std.contracts docs/specification/20-nikaia-advance.md docs/specification/adr/adr-async-v7.md tests/compiler/tests/a_strategy_that_starts_nothing_is_asked_again_after_its_beat.nika tests/compiler/tests/a_strategy_that_starts_nothing_is_asked_again_after_its_beat.stdout
Commit: A strategy that starts nothing is asked again after the time its decision names (ADR-async-v7 D51 rule 5)
Body: task::Decision gains `again: time::Duration? = null` (task.nika, std.contracts). Where a decision starts none and sets it, gate.rs arms rt::timer::wake_at (the clock sleep uses) instead of wake_by_ref, and does not ask before that time unless a task of the form ends; covers the group gate (room_in/want), a task's own strategy (Waiting::own_admits, queues_admitted), detached admission_first and par_iter's Admitting (par.rs). task::Adaptive returns what is left of its beat (next_ask, at most T). ADR-async-v7 D51 rule 5 addendum and Part II 12 paragraph. Fixed on the way (same commit, nothing could show it before): a std.contracts field default `null` left out of a literal lowered to Rust `null`; emit_text.nika held_nullable now writes None. Rust added under ADR-platform-layer-v1 (the timer arm in gate.rs, par.rs), for #557 / #125.
Fixes: #3710
Tests: new a_strategy_that_starts_nothing_is_asked_again_after_its_beat green (fails on $NIKAIA_OLD: NK1107 no field `again`; the same program without `again` asks 4118 and 4100 times in 100 ms); --filter admission (9), a_pausing_par_iter_step (5), detached (17), par_iter (29), over_budget (4), stage (4), an_own_strategy, a_strategy_sees_tasks, a_package_strategy, async_a_loop_of_ten_thousand green; clippy, fmt, pre-push (expectations 833) green; nikaia-std --lib task:: ok
Gate: green
Deviation: task::Adaptive sets `again` to what is left of its beat (beat minus the time since the last start, or since the stage opened while its tasks have not halted), not a flat T: a flat T asked after a start mid-beat lets up to 2T pass between starts, against D51 rule 5's one start per T
Found: none
Needs: none
Changelog: Admission: task::Decision's `again` names when a strategy that started none is asked again; the runtime arms a timer instead of asking every round, and task::Adaptive sets it to its beat
Issue: complete
Friction: none
Reviewed: 78fafa7d89717ab79cae8fba3fee81e0c1d0b964c6ed5f8c8b72a268c784789d
Pushed: local 6a82fb47680cbfb217a1324e6dbb795e84865ae5
Disk freed: none (cache 542M kept, / 46G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
