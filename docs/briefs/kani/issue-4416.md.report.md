Result: done
Files: tools/kani.nika tools/kani.allow.toml tests/compiler/tests/kani_driver_takes_an_absolute_project.nika tests/compiler/tests/kani_driver_takes_an_absolute_project.stdout
Commit: tools/kani.nika: accept an absolute --project path, run nikaia test in the project as --project .
Body: The guard `path::is_below(project) && process::is_operand(project)` refused every absolute path. Now `nikaia test --kani` runs with `dir: project` and `--project .` (no argument starts with `/`, ADR-raw-sinks-1 D18), `tests/` is read with `fs::read_dir("tests", fs::Root::Dir(project))`, and the test place's tag hashes `fs::canonical(".", fs::Root::Dir(project))`, the same canonical name as before. `tools/kani.allow.toml` states `untrusted-paths-read = ["args"]` in the form ADR-raw-sinks-1 D20 decided; nothing reads that file yet, so `nikaia check tools/kani.nika` shows one NK1308 warning (warn mode) on the `read_dir` root.
Fixes: #4416
Tests: new kani_driver_takes_an_absolute_project (relative and absolute runs print the same lines) passes; on HEAD's tools/kani.nika it failed (exit 2, the same: false); kani_driver_names_a_refusal, a_contract_that_frees_a_block_vec_is_verified_by_kani, a_map_read_unwinds_to_the_run_bound, a_dropped_block_vec_is_verified_by_kani, a_crossing_shared_value_is_verified_by_kani pass; pre-push green
Gate: green
Deviation: none
Found: ADR-raw-sinks-1 D20 (a single-file program's allowances in `DIR/NAME.allow.toml`) is decided but not built: no source in crates/ reads `.allow.toml` (`grep -rn allow.toml crates` finds nothing), so `nikaia check tools/kani.nika` with `tools/kani.allow.toml` holding `[allow]\nuntrusted-paths-read = ["args"]` still prints `warning[NK1308]: project.clone() reaches the root fs::Root::Dir(project.clone()) of fs::read_dir ...`; should print no NK1308 per D20 item 1; suspected place: the manifest's `[allow]` reading in the project layout (crates/orchestrator), cause traced to the missing build
Needs: none
Changelog: `nikaia run tools/kani.nika -- --project DIR` takes DIR as an absolute path too
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 926M, disk 22G free)
Reviewed: 5e2abee855ea88d0cbb436867fac8ca9d60275bedc69aed41d19042b22eafc85
Pushed: local 1725f2acf2c362086412ac7d7cdd81cf274b5f95
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
