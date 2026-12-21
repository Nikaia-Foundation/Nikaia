Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/a_root_passed_to_a_callee_is_judged_at_the_call.nika tests/compiler/tests/a_root_passed_to_a_callee_is_judged_at_the_call.stderr tests/compiler/tests/a_root_passed_to_a_callee_is_judged_at_the_call.stdout
Partial: crates/nikaia-std/src/compiler/lowered.rs
Commit: A root passed to a function that opens a path under it is judged at the call (ADR-raw-sinks-1 D11)
Body: Cause traced by this run: prover_raw_sink's fs:: branch skipped a root it could not see (`raw_sink_dir` null, not scratch), so a parameter `r` at `root` was never carried to callers as a ParamSink. Now a name at the `root` parameter that reads a parameter (`raw_sink_carried_root`, by the contract's param name `root`, `raw_sink_root_param`) is a root part carried with root_part, and `raw_sink_through` judges a root_part sink as at the operation (`raw_sink_root_through`: Dir's parts, its joins under the D14 guard, a carried name passed on). Second defect, same area and same commit: `raw_sink_root` returned any method call before the name lookup, so `at.clone()` of a bound root was never resolved (`let at = fs::Root::Dir(dir)` then `fs::exists("x", at.clone())` was silent on develop; a guarded join passed by `.clone()` now passes through calls). Probe a.nika (issue's): develop `Checked`, now `warning[NK1308]: \`d\` reaches the root \`r\` of \`fs::read_dir\`, ... through \`listed\``. First commit (adr-rename, check-adr-refs: guarded on a binding without mut): both scripts guarded a `let mut` (and adr-rename a loop variable), which proves nothing (the direct form warns on develop too); the fix surfaced it, so each now rebinds immutably before its guard. drive.nika NK1308 count unchanged (328 old and new).
Fixes: #2591
Pushed: local 82b3ede7d89478754ae42cfdee64bbbf68aca2c6
Tests: new a_root_passed_to_a_callee_is_judged_at_the_call (failed on $NIKAIA_OLD: no warnings, passes now, --both-settings); --both-settings filters root 15, raw_sink 9, sink 10, outside 40, untrusted 8, path_guard 7, adr_refs, adr_rename, drive_scripts_only, pre_push_staged_only all ok; NK1308 sweep of scripts/*.nika old vs new: only adr-rename/check-adr-refs changed (fixed in the first commit); lower-std fixpoint held; clippy, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A root from outside passed to a function is a raw sink at the call: `listed(fs::Root::Dir(d))`, where `listed` opens a path under its parameter, now draws NK1308 as `fs::read_dir(".", fs::Root::Dir(d))` does, through any number of functions that hand the root on; a name bound to a root is judged through a `.clone()` too.
Issue: wrong I7: the cause was not raw_sink_parts near line 2803; the fs:: branch of prover_walk.nika skipped a root it could not see as `Dir` (a parameter) without carrying it to callers, and raw_sink_root did not resolve `.clone()` of a bound root
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 4.4G, / 8.4G free; entries over 100 MB newer than the brief: rust-library-splice and rust-library-user (two hashes each, 757-841 MB), not from this run's tests
Reviewed: 3c881660610145d3f7016f8500550eae7318b70ee5c8c62f31ca3b85c3463aaa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
