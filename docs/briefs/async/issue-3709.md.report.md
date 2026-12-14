Result: done
Files: crates/nikaia-std/src/task/gate.rs tests/compiler/tests/an_own_strategy_under_a_gate_sees_time_pass.nika tests/compiler/tests/an_own_strategy_under_a_gate_sees_time_pass.stdout
Commit: A task's own strategy under a gate is shown the time that passed
Body: `Waiting` keeps `since` (the group's open, then each own-strategy decision); `queues_admitted` and `own_admits` now ask through `own_load`, which fills `elapsed` from it, as `GateState::load` and `admission_first` do (ADR-async-v7 D51, a clock read under ADR-platform-layer-v1). `asked` (a never-pausing task, asked once at its start) and `decide_program` (a fresh `Adaptive` per call) still show 0: a first decision has no earlier time, as the gate's own first decision does.
Fixes: #3709
Tests: new an_own_strategy_under_a_gate_sees_time_pass fails on HEAD's std (NIKAIA_SYSROOT on a HEAD copy: both "time passed seen" lines false), passes now; --both-settings green for it and the filters admission_strategy_sees, a_strategy_sees_tasks_start, adaptive_admits_in_stages, an_admitted_task, a_child_handle_over_its_block, async_admission (6); clippy, cargo fmt, pre-push (expectations 833) green
Gate: green
Deviation: none
Found: A user struct named `Seen` is taken for std's `Seen[T]` (the guard `SharedMut.get()` returns): `struct Seen {\n\ta: SharedMut[i64],\n}\n\nfn main() throws {\n\tlet x = SharedMut(0)\n\tlet s = Seen { a: x }\n\tprintln(f"{s.a.get() > 0}")\n}` gives `error[NK1188]: You can't order two \`Seen[i64]\` values with \`>\``; the same program with the struct named `Foo` prints `false`, and a user type may take any name no ADR reserves; suspected crates/nikaia-std/src/compiler/check_compare.nika (its "Seen" entry, line 42) or check_core_call_on.nika:426 resolving the name to the user's struct, check: rename the std type in the checker's lookup and re-run
Needs: none
Changelog: A strategy given by `admission:` to one task under a gate is shown `elapsed`: the time since its group opened or its last decision, so `task::Adaptive`'s beat passes there too (D51).
Issue: complete
Friction: none
Disk freed: none (cache 541M, disk 48G free, no new entry over 100 MB)
Reviewed: ffe1a519230feef2a2417fd007a647427ebe2b12468e98442cf24d113d1d541d
Pushed: local 353939c040b08b43d26cfc9a0bca9fa098104fe8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
