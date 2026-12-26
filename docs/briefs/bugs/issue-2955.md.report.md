Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/modules.rs crates/nikaia-std/src/compiler/lowered/project_tests.rs crates/nikaia-std/src/compiler/modules.nika crates/nikaia-std/src/compiler/project_tests.nika crates/nikaia/src/modules.rs tests/compiler/tests/a_test_program_told_a_declared_crate_is_out_of_reach.nika tests/compiler/tests/a_test_program_told_a_declared_crate_is_out_of_reach.stdout tests/compiler/tests/a_test_program_reaches_its_package_rust_crates.nika tests/compiler/tests/a_test_program_reaches_its_package_rust_crates.stdout
Commit: A test program reaches the Rust crates its package declares (ADR-269 D22)
Body: Probe (package r, nikaia.toml `[dependencies]\nregex = { type = "rust", version = "1" }`, tests/t.nika `use regex`, `nikaia check tests/t.nika`) gave NK1341 "`regex` is declared in the project's `nikaia.toml`, but this file can't reach it." on develop 6be7e5ecc; ADR-269 D22 says a test program may `use pk` for every `[dependencies]` entry "as the package's own code may", so it now checks. Cause traced as the issue suspected: modules_collect_program_test (modules.nika) and Rust Gathered::program_test_open (`foreign: no_foreign()`, now `foreign_beside(entry)`, one word of Rust in the adapter) gave a test program no foreign crates or descriptions; project_tests_program_manifest now carries manifest_foreign_crates as `foreign`, project_tests_program_toml writes each Rust crate as written (a `path` made canonical), and the new project_tests_contracts_copied copies the package's `contracts/` beside each build copy (alone, batch project, each batched program). The NK1341 "declared but out of reach" branch #2686 added (and its `declared` plumbing through a_use_refused, ModulesHost::use_refused and the Rust host) is dead now and removed; its test is replaced by a_test_program_reaches_its_package_rust_crates (check, nikaia test alone, eight batched, calling a described path crate `keeper`).
Fixes: #2955
Tests: a_test_program_reaches_its_package_rust_crates failed on $NIKAIA_OLD (check: 1 NK1341, test alone 0/1, batched 0/8) and passes on the new build --both-settings; a_test_program_reaches_its_package_dependencies, use_refused_no_dependency_nk1341 (--both-settings), lsp_diagnostics green; cargo test -p nikaia --lib modules:: green; clippy -D warnings clean; cargo fmt; lower-std fixpoint stable (lowered.rs digest unchanged after the second build); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A test program tests/NAME.nika reaches the Rust crates its package declares, with the package's descriptions in contracts/, in nikaia check and nikaia test (ADR-269 D22); the NK1341 "declared but out of reach" message is gone.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 7.2G free, no new cache entry over 100 MB)
Reviewed: f99e459c0b866c1367a57ff9f68e38fd4389de45798e4194812af7c7bb1419b8
Pushed: local 7553bc97ae3051224dc24ae56522ec37f61934bd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
