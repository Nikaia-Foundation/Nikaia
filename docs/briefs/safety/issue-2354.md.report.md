Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_claims.rs crates/nikaia-std/src/compiler/lowered/prover_passes.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_claims.nika crates/nikaia-std/src/compiler/prover_passes.nika crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_sink_in_a_called_function_is_asked_at_the_call.nika tests/compiler/tests/a_sink_in_a_called_function_is_asked_at_the_call.stderr tests/compiler/tests/a_sink_in_a_called_function_is_asked_at_the_call.stdout
Commit: A raw sink a function's parameter reaches is asked at each call (NK1308)
Body: The prover's pass 1 now also records, to a fixpoint, each free function's raw sinks (html::Raw, process::run, fs root and path parts) that a parameter reaches, carried through let, for and assignment (prover_scope carried/carried_from, prover_claims ParamSink, prover_state sinks/known_sinks). Pass 2 then asks every call of that function with its argument, naming the sink "through `f`" (ADR-raw-sinks-1 D2, ADR-396 D1); a D14 path guard inside the callee still passes. Method calls are not summarised yet. In scripts/ the direct NK1308 warnings are unchanged and the new ones are warnings only (drive 24->171, agent 11->19, solver 5->12, four other scripts 0->2..4; raw-sinks = "warn").
Fixes: #2354
Tests: new program a_sink_in_a_called_function_is_asked_at_the_call (4 NK1308, --both-settings) passes, and FAILED on the binary built before the fix; a_root_built_from_outside_is_a_raw_sink, a_path_guard_proves_a_name_under_a_clean_root, raw_sink_predicates, raw_sinks_manifest_keys, a_raw_sink_warning_leaves_an_untold_type_refused, raw_sink* (4) pass; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: a pub function's parameter at a sink is not reported, against ADR-raw-sinks-1 D6: `pub fn run_it(name: String) { let _ = process::run(name, []) }` called from main with a cli argument gives no NK1308 on HEAD before this fix, and inside run_it it still gives none (it should warn, D6); suspected: prover_walk.nika prover_function does not seed pub parameters as outside sources (check: taint the args when the function is pub)
Needs: none
Changelog: A raw sink reached through a call is reported - NK1308 now follows an outside value into a private function's parameter and reports the call, naming the sink "through `f`".
Issue: wrong I7: the cause was not private-only tainting; pub fn params are not tainted either, and no raw-sink summary existed for any callee
Friction: commit.nika and test --bless do not create a missing .stderr: bless wrote only .stdout until an empty .stderr was touched
Disk freed: none (cache 954M, disk 12G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: f6b67e811094a29188c3007692ec265c98c9a5fa58ee92f63584ed5f433fb9a3
Pushed: local fa71afb0d23e124e159f87fc3ce096dc87749dcb
