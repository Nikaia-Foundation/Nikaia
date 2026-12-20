Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_parameter_read_back_through_a_loop_carries_the_option_sink.nika tests/compiler/tests/a_parameter_read_back_through_a_loop_carries_the_option_sink.stderr tests/compiler/tests/a_parameter_read_back_through_a_loop_carries_the_option_sink.stdout
Commit: Carry the option sink of a text parameter read back from a list for process::run
Body: Three causes, all fixed. (1) prover_calls.nika outside_source had no list literal, tuple or repeat case, so carried_param(`[p.clone()]`) was null (`for a in [p]`, `let args = [p]; for a in args`, `let args = if s { [..p] } else { [p] }`). (2) prover_walk.nika: a push or assignment of a parameter-read value never carried the receiver, unlike taint (outside_fills); new prover_carried_fills runs outside_fills on scope.carried (`args[0]` after `args.push(p)`, `base = args[i+1]` in a while). (3) prover_for marked a followed list's element proved and dropped the list's text-parameter items in option_carried; the element now keeps them, and raw_sink_option_items judges them in its place (new raw_sink_element_carried), so the sink goes to the callers and taint on the element's rest draws nothing (scripts/drive.nika stays clean). New true warnings in scripts the old binary missed: gate.nika:481 (`--base` from cli at the start of the git diff argument), solver.nika:2151 (`--engine` from cli at the start of an argument).
Fixes: #3354
Tests: new test a_parameter_read_back_through_a_loop_carries_the_option_sink: on the old binary 9633bbf8b it prints no NK1308, so it fails; with the fix it gives 4 warnings and passes under --both-settings. --filter a_parameter 47/47, process_run 5/5, raw_sink 16/16, operand 7/7, option 91/91; on the first run after each build 7 option tests (none about raw sinks, e.g. optional_code_parameter) failed "settings disagree" and passed alone and on a rerun. The issue's probe and the forlit/forbound/foriter/index0 shapes warn now. Fixpoint holds; clippy clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text parameter put into a list and read back from it (a `for` over the list, an item of it, a list literal or an `if` that picks one) carries the `process::run` option sink (NK1308) to the callers, as one passed straight on does.
Issue: wrong I7: the loop variable was not the only cause; outside_source missed list literals, and a push never carried the list (prover_calls.nika, prover_walk.nika prover_for/the block walk), so `args[0]` and `for a in [p]` failed too
Owner: none
Comment: none
Friction: 7 option tests (a_comptime_option_crosses, optional_code_parameter, ...) failed "the settings disagree" on the first --filter option run after each new build and passed when rerun
Disk freed: none (target/nikaia-project-tests 1.4G kept, / 4.7G free, no new cache entry over 100 MB)
Reviewed: c9bc540440562035589ddf7bfddde97df6b705d80b450577e8088d277273fac8
Pushed: local 46feebef3e8e02f29f84acf904801ae999b3aa21
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
