Result: done
Files: crates/nikaia-compiler/src/comptime_driver.nika crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/grammar_run.nika crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_driver.rs crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered/grammar_run.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/project.rs crates/orchestrator/src/project.rs docs/specification/adr/adr-002.md tests/compiler/tests/std_is_compiled_optimized_in_every_build.nika tests/compiler/tests/std_s_dependency_tree_is_compiled_optimized.nika tests/compiler/tests/std_s_dependency_tree_is_compiled_optimized.stdout
Commit: build: std's dependency tree compiled at opt-level 3 like std (ADR-002 D7)
Body: The generated root manifest, the build-time bundles and the grammar parsers now end in one `[profile.dev.package.<name>] opt-level = 3` entry for each crate `cargo tree -p nikaia-std -e normal,no-proc-macro --target T` resolves under std. The Nikaia code is `cr_std_tree` and `cr_std_tree_profile` in comptime_driver.nika. The list is kept in `std-tree` beside the manifest, keyed by the lock, the manifests, the triple and `--locked`, so Cargo is asked again only when one of them changes. Each manifest is written once with the list kept there and rewritten only when the list changes. Rust: the `Workspace.std_tree` field, which `render` appends verbatim, and `write_workspace(rust, std_tree)`; for #557/#125 that is plumbing only, no decision. `cargo build -v` in a fresh target dir shows opt-level=3 for all 70 crates of std's tree, the program at 0, no "did not match" warning. Callgrind, `nikaia build` with no [build] table, HEAD a81e01898 against this change: the #3490 probe (100 000 println into a pipe) 44,935,070 against 44,913,874 Ir (it reaches no std dependency, only 449 Ir/line now, under the 1,106 before #3056); 200 000 lines through `lines()` and `contains` (memchr) 420,186,337 against 233,033,458 Ir. ADR-002 D7 is amended with the decision and the figures.
Fixes: #3489
Pushed: local 5c7fb99d43d9b4fe8ba301fc4576d3c6a09552b8
Tests: new std_s_dependency_tree_is_compiled_optimized: fails on $NIKAIA_OLD (memchr and task-block not at opt-level 3), green on the new binary; std_is_compiled_optimized_in_every_build now stops at the std-tree mark, its .stdout unchanged, green; std_compiled_once, parser_grammar_words, a_build_time_run_takes_exactly_its_counted_steps green; orchestrator and nikaia `--lib project::` green; clippy -D warnings clean; lower-std fixpoint stable; pre-push green (expectations 965)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Build: the crates std depends on (memchr, hashbrown, task-block, rustls, ...) are compiled optimized in every build, like std itself (ADR-002 D7). The list comes from Cargo's resolve of the build, so a program's own native dependencies keep the project's opt-level. A memchr-bound text search costs 45 % fewer instructions in a default build.
Issue: complete
Friction: none
Disk freed: probe targets in the scratchpad; target/nikaia-project-tests 1.3G, / 24G free, no new entry over 100 MB
Reviewed: 8e11b6f5f442b69a4086228fa54a15d482be9f08137aa82f9160c1723bc0cd5e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
