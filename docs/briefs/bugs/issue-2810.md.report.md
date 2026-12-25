Result: done
Files: crates/nikaia-std/src/compiler/prove_run.nika crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prove_run.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_function_that_starts_its_value_passes_an_option_sink.nika tests/compiler/tests/a_function_that_starts_its_value_passes_an_option_sink.stdout
Commit: Read where a function's value starts at the option sink of process::run
Body: ProverOutside gains starts/unstarted (prover_calls.nika: prover_start per handed-back value, -1 for a literal piece, clean part or root path under a clean dir, else a parameter's position, else unstarted), settled across prove_outside rounds (prove_run.nika); raw_sink_option_start and the let binding (prover_walk.nika) read a call of the program by its callee's start (raw_sink_call_start); reads_clean also reads method calls and paths over clean parts.
Fixes: #2810
Tests: new a_function_that_starts_its_value_passes_an_option_sink (7 cases, both settings) passes, FAILED on the unfixed compiler ($NIKAIA_OLD: NK1308 on the waiter, tag, bound-name and ext("./"+name) cases); tests/compiler filters raw_sink 14, outside 48, untrusted 8, option 78, prover 3, proved 55, root 18, join 42 all ok both settings; probe checks clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a call of a function of the program at the start of a process::run argument is judged by where the values it hands back start (ADR-raw-sinks-1 D18 item 1), so `waiter(sha, "pid")` returning `abs("target/x") + ...` no longer draws NK1308
Issue: wrong I7: no OutsideProof::operand_proved exists; the cause is raw_sink_option_start (prover_walk.nika), which gives no start for a call to a program function, so D18 judges the call's whole value
Owner: none
Friction: none
Disk freed: 0 (cache 1.7G, / 9.3G free; new entries rust-library-splice/3cc504a8 868M, rust-library-user/3cc504a8 776M)
Reviewed: bd42879ed4e0f4f81d6927fbc6b3ac77aab289eef8b1301918e405eb61ea49d1
Pushed: local 77430ecc5a3928c0b4e0c2767b6538181fdbb788
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
