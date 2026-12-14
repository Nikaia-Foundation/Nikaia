Result: done
Files: crates/nikaia-std/src/compiler/emit_needs.nika crates/nikaia-std/src/compiler/emit_program.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_needs.rs crates/nikaia-std/src/compiler/lowered/emit_program.rs crates/nikaia-std/src/compiler/lowered/project_batch.rs crates/nikaia-std/src/compiler/project_batch.nika crates/nikaia/src/comptime_run.rs crates/nikaia/src/modules.rs crates/nikaia/tests/it/grammar_lowering.rs tests/compiler/tests/a_grammar_of_seventy_chained_rules_builds.nika tests/compiler/tests/a_grammar_of_seventy_chained_rules_builds.stdout
Commit: Generated crates set #![recursion_limit = "512"]: a grammar's chained closure parsers no longer pass rustc's default 128
Body: EMIT_PROGRAM_RECURSION_LIMIT (emit_program.nika, comment names #2714 and ADR-314 D3's precedent in crates/nikaia/src/lib.rs) is written at the root of every generated crate: a single-file program's preamble (not when lowered as a batch module or for std), the multi-file/package root via EmitNeeds::preamble(root) (modules.rs passes `build.crate_root == "crate"`, so a package spliced under a hand-written [rust-library] root gets none; comptime_run.rs passes true for a comptime program), and the nikaia test batch crate's header (project_batch.nika). The grammar run's parser driver starts from the program's lowered text, so it carries it too. The cargo-built bundles (cr_bundle_source, the run bundle) instantiate no grammar and were left alone. Rust added: two call-site arguments (modules.rs, comptime_run.rs), for #557 / #125; grammar_lowering.rs's emit() strips the line, since its fixtures are include!d into a module and an inner attribute cannot sit there.
Fixes: #2714
Tests: new tests/compiler/tests/a_grammar_of_seventy_chained_rules_builds (70 chained rules, debug) failed on the unfixed compiler ("Reached the recursion limit while instantiating <{closure@...} as Parser<..., i64, ...>>::parse_next"), passes --both-settings after; tests/compiler --filter grammar_ 90/90; a_rust_library_splices_a_hand_written_root ok; it grammar_lowering:: comptime:: comptime_compiled:: 66/66; packages/yaml 38/38 on the current pin; lower-std fixpoint clean; clippy, fmt, pre-push green
Gate: green
Deviation: the Done-when check of packages/yaml on winnow-grammar a310181 was not run here: applying docs/briefs/yaml/issue-2703.patch changes the shared checkout's Cargo.lock, Cargo.toml and nikaia-std grammar.rs (a cold rebuild for every agent); the supervisor's comment makes it item 3, the rerun of #2703 on top; `nikaia lower packages/yaml/src/main.nika` now writes the limit at line 4 of yaml.rs, and the supervisor measured that yaml.rs builds at 140 on a310181
Found: none
Needs: none
Changelog: Generated crates raise rustc's recursion limit to 512 - a grammar with a long chain of rules (some 70 and more) no longer stops the build of a program, package or test batch at rustc's default of 128.
Issue: broke I8: the issue body's first To build and the first comment contradict the second comment (the first comment refused the limit as routing around a winnow-grammar defect); the decision lives only in the last comment
Owner: none
Comment: #2703 The recursion limit is in (#2714): every generated crate root now opens with #![recursion_limit = "512"]; rerun the pin to a310181 on top, and check packages/yaml's 36 tests there.
Friction: none
Disk freed: none; target/nikaia-project-tests 5.7G, / 7.4G free; new cache entries over 100 MB: 2262 MB target/nikaia-project-tests/yaml-facade/debug 781 MB target/nikaia-project-tests/rust-library-splice/0f0bbe5f4e31fc79dd6fbf4d78d1b18bb70603d767772387433a51cb661840a3 
Reviewed: eb923be9352c941979657fb193f1b390c50362ca18a9d7289851c18393519408
Pushed: local 5ce0f1d168b3c649a3f2aee048d98135978f301a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
