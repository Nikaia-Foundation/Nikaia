Result: done
Files: step 1 c54e7174 (project.rs run_fast.rs orchestrator cache toolchain check); step 2 4f2c15cf (project_drive.nika + lowered, project.rs, main.rs, run_fast.rs, orchestrator/src/cache.rs, tests/compiler/tests/run_again_says_its_warning_once_and_reads_nothing.{nika,stdout})
Commit: c54e7174 nikaia run: a built program's run asks rustc for no version (the held answer, #2151); 4f2c15cf nikaia run: an unchanged file runs again from the record of its last run, not read or checked again
Body: How it works: a run of a file outside any project writes a record (project_drive_ran_write in project_drive.nika) under the kept root's ran/<sha16 of the path given>. The record holds a key, the binary, the slot key, len:mtime:digest of every input (sources, reads, cache assets) and the warnings said. The next run checks the record (project_drive_ran) before project_for_file. On a hit it says the stored warnings once, touches the slot and execs the binary. Nothing is parsed, and rustc is not started: its version is the held answer from #2151. The key is the compiler identity, rustc version, std bundle stamp, settings, allowlist and the NIKAIA_/RUST/CARGO variables; a run where cargo sets a linker or flags gets no record. Rust plumbing added (for #557/#125): project.rs Ran/RAN, say(), ran_key, run_again, LowerHost::inputs, free launch_vars; main.rs reports_asked; orchestrator Cache::assets_of; comptime_run::rustc_version made pub(crate)
Fixes: #2421
Pushed: local 4f2c15cf
Tests: new run_again_says_its_warning_once_and_reads_nothing passes --both-settings (one warning per run, relative and absolute; the kept copy is not rewritten on a hit, and is rewritten after a change); the old binary fails it (read again: true); strace of a hit shows execve of the program only, no rustc; cargo test orchestrator cache:: 24 ok, nikaia project:: 10 ok; clippy, fmt, pre-push green; lower-std fixpoint holds
Gate: green
Deviation: the replay was decided by ADR-300 D8 (never say anything twice within a run): a hit replays the stored warnings once, as Cargo and the lower cache do; the no-parse count is the kept copy, because run_by_relative_and_absolute_path_compiles_once does not exist in the tree
Found: none
Needs: none
Changelog: nikaia run of an unchanged file starts its built program at once from a run record, with no parse, check or rustc --version; its warnings are said once per run
Issue: wrong I7: the doubled lines are two processes (pre-push.nika re-runs itself through slot.nika by its absolute path), one run prints each warning once; broke I5: Done when counts parses as in run_by_relative_and_absolute_path_compiles_once, a test that does not exist in the tree
Owner: none
Comment: none
Friction: scripts/commit.nika and scripts/pre-push.nika print a page of NK1308/NK1310 warnings on every run; a probe of drive.nika -- --help started a driver instead of printing help
Disk freed: none; target/nikaia-project-tests 1.5G, / 11G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
