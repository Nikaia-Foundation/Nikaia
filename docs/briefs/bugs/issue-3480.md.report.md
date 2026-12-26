Result: done
Files: crates/nikaia-std/src/tasks.rs tests/compiler/tests/known/an_async_group_catch_takes_a_std_error.nika tests/compiler/tests/known/an_async_group_catch_takes_a_std_error.stdout tests/compiler/tests/an_async_group_catch_takes_a_std_error.nika tests/compiler/tests/an_async_group_catch_takes_a_std_error.stdout
Commit: A std error a task throws crosses to its group's catch as itself
Body: A task on the pool hands its error across as `Carried`, which keeps the error itself only for types `main` registered (the program's own); `io::IoError` crossed as its message, so the group's `catch`, typed `io::IoError`, reached `error::reopened::<IoError>` with a box holding none and hit its `unreachable!`. `tasks::crossed` now tries std's own throwable error types first (`io::IoError`, `grammar::ParseError`, `regex::Error`, `lock::Overtaken`, `cleanup::Failure`; `STD_CROSSING`), and the registration shares one `crosser::<T>`. The known-defect test moves into `tests/`.
Fixes: #3480
Pushed: local 0d7f25ee3bc795102c77327c5e824bbecf212b7b
Tests: an_async_group_catch_takes_a_std_error --both-settings ok, failed before (HEAD's tasks.rs: `entered unreachable code: the emitter asked holds first`); 34 neighbours (async_group, supervis, crossing, the async tests naming IoError) ok; clippy nikaia-std clean; pre-push green (expectations 894)
Gate: green
Deviation: the test keeps the known-defect name `an_async_group_catch_takes_a_std_error`, not the issue's `async_group_catch_takes_a_std_error`, as `nikaia test --known` would move it
Found: none
Needs: none
Changelog: A task's `std` error (`io::IoError` and the like) now reaches its group's `catch` as itself instead of stopping the program with an internal error.
Issue: wrong I7: the emitter's group-catch arm was not at fault (an untyped catch has no `holds` to ask); the error lost its type crossing the pool thread, since only the program's own error types were registered to cross as themselves
Owner: none
Comment: none
Friction: none
Disk freed: none (project-tests cache 2.0G, disk 6.1G free, no new entry over 100 MB)
Reviewed: 8707e1896fe5d871984df3a5e675896c25cc105e7491bd4c5fe03642e194d4ac
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
