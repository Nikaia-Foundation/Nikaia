Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_core_leaves.nika crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_core_leaves.rs tests/compiler/tests/grammar_entry_input_made_in_the_call_is_kept.nika tests/compiler/tests/grammar_entry_input_made_in_the_call_is_kept.stdout tests/compiler/tests/grammar_entry_input_made_in_the_call_is_kept.stderr
Commit: tether: a grammar entry's input made in the call is kept beside it (Part II 10.6, ADR-283 D24)
Body: A grammar entry whose result views its input, called with an input made in the call (`Pairs::p(Bytes(...))`, `Pairs::p(f"b:{n}")`), lowered to `parse(&*Bytes(...), ...)` and rustc refused it (NK1343, temporary value dropped while borrowed). made_arguments (buffers.nika) now counts an entry's `input` (typed `?` in its contract) as lent, so the keep plan keeps such an input beside the call, and emit_core_grammar_entry hands it as `&**(keep).put(input)`. Found on the way to #2496: typed reads now hold views, and grammar_members_builds_a_struct reads a `Bytes(...)` made in the call.
Changelog: A grammar entry called with an input made in the call (`G::entry(Bytes(...))`, `G::entry(f"...")`) whose result views the input builds: the input is kept beside the call.
Reviewed: 2d72c7b773a460cd3d6db43f1e67a2978b49fd31204b3dd3a54bc71ab884be71
Pushed: local 6b4d822e81ab7964aa118d559dbb2364dfacd223
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
