Result: done
Files: crates/nikaia-compiler/src/emit_sums.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_sums.rs crates/nikaia-compiler/src/lowered/project_batch.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/project_batch.nika crates/nikaia-compiler/src/project_drive.nika tests/compiler/tests/known/a_batched_run_keeps_the_warning_on_a_private_type.nika tests/compiler/tests/known/a_batched_run_keeps_the_warning_on_a_private_type.stdout tests/compiler/tests/a_batched_run_keeps_the_warning_on_a_private_type.nika tests/compiler/tests/a_batched_run_keeps_the_warning_on_a_private_type.stdout
Commit: nikaia test: a batch says rustc's warning on a private type, so the settings agree
Body: The batch's crate allowed private_interfaces and private_bounds, a program built alone does not. A passing batched run was kept without the warning, a later run at both settings took it at one setting and built the program alone, with the warning, at the other. The batch's header now uses the allow line of a program alone (EMIT_PROGRAM_GLOB_SHADOWING), so a cited program is built alone at each setting. The header is part of the key of kept runs, so runs kept before are not taken. An error sum that is pub only because the program is lowered as a module allows private_interfaces on itself, else its private members would send many programs out of the batch for nothing. No hand-written Rust.
Fixes: #5625
Tests: a_batched_run_keeps_the_warning_on_a_private_type failed on the unfixed compiler (committed first as a known defect, 16fda0e2) and passes now, moved by nikaia test --known; 163 touched test programs green at --both-settings, among them the two tests the issue names, which also pass run alone right after; the batches' rustc output cites only the programs' own pub functions; lower-std cycle twice; it grammar_lowering and units::project 43 passed; clippy green; pre-push green (expectations 1289 tests). No test pins the allow on the error sum: without it programs are only built alone, more slowly.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia test` no longer fails now and then with "the settings disagree" where a `pub` function names a private type: a program run in a batch keeps rustc's warning, as one built alone does
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 3.2G, 31G free on /; no new entry over 100 MB
Reviewed: f322feb7f0f5f1871df8a0e2ea09eb6b8818ca4b840aa4f9d6343a453bab4af7
Pushed: local 4e4c3912ef904cfcedcdaec4d4310fa2f092f614
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
