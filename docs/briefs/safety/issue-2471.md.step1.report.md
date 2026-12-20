Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_clean_local_leads_a_guarded_join_a_function_hands_back.nika tests/compiler/tests/a_clean_local_leads_a_guarded_join_a_function_hands_back.stdout tests/compiler/tests/a_clean_local_leads_a_guarded_join_a_function_hands_back.stderr
Commit: raw path sinks: a clean local leads a guarded join a function hands back
Body: A function that joins a path-component-guarded name after a local bound once from a literal, the environment or a program function's proved value (`let base = env::var("HOME") ?? ""; return f"{base}/{key}"`) handed back NK1308 at its caller, while the same join with the prefix as a parameter passed (ADR-raw-sinks-1 D14, #2375). OutsideProof now keeps such locals as clean (reads_clean) and lets them lead a guarded join; a local from cli::args, a parameter fed from outside or a function handing back outside still warns. Found while building #2471 (agent_transcript).
Part: #2471
Tests: new a_clean_local_leads_a_guarded_join_a_function_hands_back (6 NK1308 on the unfixed binary, 3 expected now); tests/compiler --both-settings filters a_function_handing, a_guarded_join, outside (38), raw_sink, sink green; test --std --filter prove green
Gate: green
Changelog: A local bound from a literal, the environment or a proved function result now leads a guarded path join a function hands back, without NK1308.
Reviewed: f71c07de8a16a652b32836cdb8841cd72abacedbcee031d69445a29cdba55b6d
Pushed: local 1e7063c5bd904dd001f74ea6e7a55b891ba9c2ae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
