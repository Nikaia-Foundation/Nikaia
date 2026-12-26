Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_element_of_a_list_parameter_is_checked_where_it_reaches_process_run.nika tests/compiler/tests/an_element_of_a_list_parameter_is_checked_where_it_reaches_process_run.stdin tests/compiler/tests/an_element_of_a_list_parameter_is_checked_where_it_reaches_process_run.stdout tests/compiler/tests/an_element_of_a_list_parameter_is_not_checked_at_the_call_as_the_whole_list.nika
Commit: An element of a list parameter is checked where it reaches process::run
Body: ADR-raw-sinks-1 D18.1: a picked element of a list parameter (`args[1]`, `let e = args[1]`, a tuple part in a `for`) at the start of a `process::run` argument is carried to callers as a new `element` sink. The call draws NK1308 under `raw-sinks = "warn"`. Through the #2773 carried-site mechanism (RawCarriedCall/Relay), the check runs in the callee on the element that reaches the sink, never on the caller's whole list or on argv[0]. Before this, #3131's `raw_sink_picked_element` dropped the sink, so `-x` passed through `bound` unchecked. The #3131 test's `paired` now gets the words after the program's path, because by D18.1 argv[0] does reach `process::run` there. scripts/gate.nika (`--base`) and scripts/solver.nika (tune paths) now warn at the call, and their default runs pass.
Fixes: #3353
Tests: the new test is green with --both-settings. It failed on the unfixed b5501f6b8: it printed `-x` twice where `bound refused`/`outer refused` were expected. The 180 raw-sink/NK1308/process_run tests pass. The probe matrix passes: issue, literal list, through a second function, let-picked, caught; `hi` runs, `-x` throws, argv[0] is not refused. The lower-std fixpoint is clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An element of a list parameter is checked where it reaches `process::run`. A function that hands `args[1]` of a list parameter to `process::run` makes its callers draw NK1308. At run time, only that element is checked, and argv[0] and the rest of the list are not (ADR-raw-sinks-1 D18.1).
Issue: wrong I7: the suspected `!function.texts[index]` branch of raw_sink_through no longer checked the whole list on develop; #3131's raw_sink_picked_element had dropped the sink, so the false refusal was gone but the element went unchecked (`-x` reached process::run)
Owner: none
Comment: none
Friction: `nikaia fmt` of prover_walk.nika rewrites about 500 lines that are not mine, because HEAD's file is not in fmt's current style. I committed it unformatted, so a fmt-only commit of that file is still owed. A `-> String` helper returning a literal, assigned to an owned `let mut`, drew NK1105 in lower-std, but the inline literal was accepted.
Disk freed: none (cache 1.8G, 7.1G free on /, no new entry over 100 MB)
Reviewed: 1e0810d71d4a904f86fa9be2e46d9d8409ed05169abe662a9a708bca2c9ad8ca
Pushed: local d4cce6918028315bff24b5bbd394ac1dcd5abf58
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
