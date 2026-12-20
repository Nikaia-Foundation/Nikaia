Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prove_run.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prove_run.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_function_handing_back_only_literals_is_not_outside.nika tests/compiler/tests/a_function_handing_back_only_literals_is_not_outside.stdout tests/compiler/tests/a_function_handing_back_only_literals_is_not_outside.stderr
Commit: A function that hands back literals only is not outside, whatever it is given
Body: A call was outside whenever one of its arguments was, so `solver_logic_dir(text)`, which returns "qflia", "qflra" or "", made its result outside once the file text was. ProverOutside now records the functions with a result (`returning`) and those that hand back a value that is not a literal (`valued`); a call of one that returns literals only (an if, a match or a block of literals included) is not outside (ADR-raw-sinks-1 D10, as a literal match). prove_outside reads the program once before its rounds so the first round already knows them. Part of #2364.
Part: #2364
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 64d8fe3ac5599ce104cc8ad5a093b20d23d3f1f218e7927c427b9c74ff7d3196
Pushed: local f3f5f34e4745933fd45c00df3f7e4364540f7598
