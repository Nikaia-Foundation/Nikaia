Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs tests/compiler/tests/an_owned_answer_kept_ties_nothing.nika tests/compiler/tests/an_owned_answer_kept_ties_nothing.stdout
Commit: A value a call answers and owns ties no parameter to the subject that keeps it
Part: #4183
Tests: an_owned_answer_kept_ties_nothing (NK1343 on the unfixed compiler), both settings
Gate: green
Changelog: A method that keeps in its subject what another call answered, where the answer owns itself, ties its parameters to nothing: a trait method in a type with view fields compiles (was NK1343).
Reviewed: bec4835fa224056430c45c06f3a48e8793b554c0d2e8f21c34e84ee317541cce
Pushed: local f89167d4200828678b90c770e3f0cbfcc4f9d1cb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
