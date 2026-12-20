Result: done
Files: see the step reports issue-4274.md.step15.report.md and issue-4274.md.step16.report.md
Commit: std: process::run and process::spawn removed, their calls refused with the edit to process::command (NK2732, ADR-process-command-v1 D6); std: a joined command's spawn is one process::Child over every step (ADR-process-command-v1 D3, D4)
Body: Step 7: the Rust run/spawn wrappers and their two std.contracts entries are removed. NK2732 (check_members, beside NK1314) refuses `process::run` and `process::spawn` and its help writes the edit to the chain. check_arith's NK1286 for options is dropped (the link check stays). The prover keys only on `process::command`. The run-time messages now say "an argument of process::command" and "process::command refused to start". Comments and docs that named the old functions are rewritten: 30 tests/compiler comments, guide/contracts.md, website/*.html (the NK1308 diagnostic re-run), page-examples EXPECTED.txt, docs/*.md and Part III 17, which now follows ADR-process-command-v1. it/process.rs and prove.rs moved to command. tools/process-command.nika and its test are deleted, since their job is done and NK2732's help replaces them. WALK_VERSION is raised to 11.0. Step 8: `process::command_spawn_join` (Rust platform primitive, ADR-platform-layer-v1; added Rust for #557/#125: Stop, Joined, about 200 lines in process.rs) runs the plan on a thread and starts each step in its own process group. kill ends every step that is still running and starts no further one. wait and try_wait answer as the joined run does.
Fixes: #4274
Pushed: local d935356c (2 commits: f4a34e2d d935356c)
Tests: new process_command_old_names_are_refused (.stderr, NK2732): on $NIKAIA_OLD (ea04317da) the program checks clean, so it fails there. process_command_join has 2 new lines; before step 8 the spawn threw IoError "a joined command is not spawned yet". process_command_join, std_process_spawn_* and process_command_endings each passed 3 times in a row. 21 touched tests/compiler programs pass. it process:: and prove::data_from_outside: 9 passed. pre-push is green on both commits (expectations: 984 tests). lower-std fixpoint holds. Workspace clippy is red on HEAD without my change: dead `vc_names_in_stmt` in lowered/view_changes.rs (another agent's file). clippy -p nikaia-std is clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: process::run and process::spawn are gone: a call is refused (NK2732) with the edit to process::command(..).<links>.run()/.spawn(). A joined command (pipe/and/or) can now be spawned as one Child, whose kill ends every step. Part III 17 describes std::process by ADR-process-command-v1.
Issue: rules-gap: Done when's git grep cannot be empty. It matches `process::runners()` (a real std function, ADR-raw-sinks-1 D19) in process.rs. It also matches the NK2732 row and prose of Part III and step 7's own test process_command_old_names_are_refused.nika, which must name the old calls. A grep for `process::(run|spawn)\(` outside those would hold.
Owner: none
Comment: none
Friction: workspace `cargo clippy --all-targets` stops on another agent's dead `vc_names_in_stmt` (lowered/view_changes.rs), so only `-p nikaia-std` could be checked
Disk freed: none; target/nikaia-project-tests 4.6G, 38G free; entries over 100 MB: rust-library-splice 882 MB, rust-library-user 922 MB (not newer than this run's work)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
