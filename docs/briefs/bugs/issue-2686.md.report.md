Result: done
Files: crates/nikaia-std/src/compiler/modules.nika crates/nikaia-std/src/compiler/lowered/modules.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/src/modules.rs tests/compiler/tests/a_test_program_told_a_declared_crate_is_out_of_reach.nika tests/compiler/tests/a_test_program_told_a_declared_crate_is_out_of_reach.stdout
Commit: NK1341 says a declared name is out of a file's reach instead of telling to declare it again (ADR-269 D22)
Body: Commit 89252e7f (step 1): project_tests_program_manifest and the new project_tests_program_toml carry the package's Nikaia [dependencies] (path canonicalized, version as written), so check, nikaia test alone and batched reach them; test a_test_program_reaches_its_package_dependencies. This commit: a_use_refused takes `declared` (the project's Rust crates the file does not reach, from modules_foreign_beside in modules_check_imports; Rust host use_refused passes it through) and NK1341 for such a name names it declared and says how to reach it; test a_test_program_told_a_declared_crate_is_out_of_reach.
Fixes: #2686
Tests: both new tests pass --both-settings and failed on $NIKAIA_OLD (NK1341 "no dependency called `pk`"/"`regex`"); ok: use_refused_no_dependency_nk1341, use_refused_alone_nk1339, use_refused_beside_nk1340, lsp_diagnostics*, batch_dependency_refused, check_of_a_test_program_reports_that_program, nikaia_test_filter_and_bless, a_library_trait_with_no_impl_runs, a_package_tests_its_own_rust, a_test_program_runs_in_its_package, run_a_test_program_names_nikaia_test; cargo test --lib project:: modules::; clippy clean; lower-std fixpoint held both steps
Gate: green
Deviation: step 2's case is a .stdout test, not .stderr: with the refusal written by eprintln line by line to a .stderr file, the test passed alone but failed under --both-settings with identical shown output; println to .stdout passes both
Found: a test program cannot `use` a Rust crate its package declares, though ADR-269 D22 says tests/NAME.nika may `use pk` "as the package's own code may": package r with nikaia.toml `[package]\nname = "r"\nversion = "0.1.0"\n\n[dependencies]\nregex = { type = "rust", version = "1" }`, src/lib.nika `pub fn one() -> i64 { return 1 }`, tests/t.nika `use regex\n\nfn main() { println("never") }`, `nikaia check tests/t.nika` in r gives today NK1341 "`regex` is declared in the project's `nikaia.toml`, but this file can't reach it." while `use regex` in src/lib.nika checks; should check (D22); suspected: project_tests_program_manifest/project_tests_program_toml (project_tests.nika) leave Rust deps out and modules_collect_program_test plus Rust program_test_open (`foreign: no_foreign()`) give a test program no foreign crates or described contracts; settle by passing manifest_foreign_crates into the view and the program toml and building tests/t.nika with `regex::Regex::new`
Needs: none
Changelog: A test program tests/NAME.nika reaches the Nikaia packages its package depends on, in nikaia check and nikaia test (ADR-269 D22); NK1341 no longer tells to add a dependency the manifest already declares.
Issue: met I1-I13; the To build left the Rust-crate case open, now a Found
Owner: none
Comment: none
Friction: a .stderr expectation written by `eprintln(line)` per line of a child's output passed with plain `nikaia test --filter` but failed under `--both-settings` with no visible difference in the shown output; `eprintln(text)` of text holding line breaks writes them as literal `\n`
Disk freed: none; target/nikaia-project-tests 556M, / 11G free of 252G, no new entry over 100 MB
Reviewed: 53023797d9948ff5c40c1eb35eff25041fb323202f4cb387ffe13125c9c8cd81
Pushed: local 0da4c43f69063c1e245a0db7899240cae0973734
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-29: auto-accepted (Result/Deviation as written)
