Result: done
Files: see the two commits: 12cdff8f (crates/unsafe/quit-signal, its README, Cargo.lock) and 4db57fec (std task_view.rs, task/moved.rs, task/group.rs, compiler emit_*/manifest/project_*/tasks_view .nika and lowered, runtime/task_view.nika, nikaia emit/main/project, spec 20/30, ADR-tasks-view-v1 headings, 3 tests)
Commit: 12cdff8f quit-signal: SIGQUIT (Ctrl+Break on Windows) wakes one thread, and a slot for a &'static place; 4db57fec task-view: a program built with [build] task-view = "yes" writes its tasks and their waits on SIGQUIT (ADR-tasks-view-v1)
Body: Rust added (for #557/#125, ADR-platform-layer-v1/ADR-tasks-view-v1 D6): the crates/unsafe/quit-signal crate (SIGQUIT via sigaction + self-pipe, Windows SetConsoleCtrlHandler + Condvar, a Miri Slot test), nikaia-std task_view.rs (records, Carried/Entered so tasks started by task::moved carry their record onto pool threads), the plumbing in emit/mod.rs (Build.task_view), project.rs (std features, runtime_dependencies(&Build)) and main.rs (`nikaia tasks PID`); the dump text and the walk are Nikaia (runtime/task_view.nika, compiler/tasks_view.nika). ADR-tasks-view-v1's decisions were bold paragraphs that check-adr-refs cannot see; turned into `### Dn.` headings, text unchanged.
Fixes: #3748
Pushed: local 4db57fec
Tests: nikaia test --filter task_view_ (tests/compiler) 3 passed (sigquit dump names the channel wait at main.nika:5 and both timer waits, exit 0; no-key vs "no" build same sha256; "on" refused naming yes and no); nikaia test --std --filter a_waiting_task_stands passed; cargo test -p nikaia --lib project::tests:: 10 passed; quit-signal cargo test 1 passed, clippy clean on linux and x86_64-pc-windows-gnu (cross check only, Miri not run locally: no nightly); clippy --all-targets clean; lower-std fixpoint clean; pre-push green. No clean fails-before run: $NIKAIA_OLD was built from the dirty tree of the first run.
Gate: green
Deviation: the hash test compares a build with no key against one with task-view = "no" rather than against a pre-issue binary; `nikaia tasks PID` sends the signal with `kill`, so it is unix only (on Windows Ctrl+Break is sent from the console).
Found:
Needs:
Changelog: Task view: a program built with `[build] task-view = "yes"` writes each task, as a tree, and where it waits (file, line, kind) to nikaia-tasks-PID.txt on SIGQUIT (Ctrl+Break on Windows) and keeps running; `nikaia tasks PID` asks for it and prints it.
Issue: met I1-I13; the issue did not say that a task started by task::moved runs on pool threads, so a thread-local current record lost it (fixed with Carried in Polled).
Owner:
Comment:
Friction: pre-push adr-refs refused every ADR-tasks-view-v1 Dn citation because the supervisor's ADR used `**D1.**` bold paragraphs, not `### D1` headings; check-adr-refs.nika only reads headings (`^#{2,4}\s+(D\d+)`), which nothing in the ADR template states.
Disk freed: none removed; target/nikaia-project-tests 534M; / 45G free of 252G (36% used); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-14: accepted the deviations: the no-key build equals the "no" build, and a_program_with_no_task_links_no_thread_start shows the no-key program starts no thread; `nikaia tasks PID` signals with kill on unix, and on Windows Ctrl+Break comes from the program's own console (GenerateConsoleCtrlEvent reaches only processes sharing the caller's console), as ADR-tasks-view-v1 allows.
