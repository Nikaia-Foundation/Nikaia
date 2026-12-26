Result: done
Files: crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/grammar_run.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered/grammar_run.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/modules.rs tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/src/limits_beside.nika tests/compiler/tests/an_option_defaults_to_a_dependencys_struct.nika tests/compiler/tests/an_option_defaults_to_a_dependencys_struct.stdout
Commit: An option's default may call into a dependency and be its struct
Body: Three faults on one path. 1) The comptime dump's shapes held only the computing unit's types; grammar_run.nika now adds the package's other files under their own names and each dependency's under `package::Name` (grammar_run_shapes_add/_qualified), and ComputeHost::dump feeds them. 2) A dependency's module in the sub-program lacked `use winnow_grammar::grammar;` (rustc: cannot find macro `grammar` in `pub mod yaml`); comptime_dependency_modules writes it. 3) The program's own ledger computed its defaults from its own units alone, so any default calling a dependency (an i64 too) became `unreachable!("a default not computed yet")` at run time; ProgramHost::own_ledger now hands the dependencies' units to InferHost (contracts::infer_package_beside), and computed_literal compiles with them. The Rust is the existing adapter glue (contracts, modules, comptime_run), no new feature.
Fixes: #2255
Tests: new tests/compiler/tests/an_option_defaults_to_a_dependencys_struct (prints 128 and 4096) green with --both-settings, and it fails on the unfixed $NIKAIA_OLD with NK1127 "`limits` can't be computed while the program is built". The issue's probe (packages/yaml) prints 128. Also green: tests/compiler filter default (13) and comptime (26), cargo test --lib modules:: contracts:: comptime_run::, clippy, fmt, pre-push, lower-std fixpoint (no change). packages/yaml: 34 pass; bounds and facade fail the same way on $NIKAIA_OLD (not caused by this change).
Gate: green
Deviation: the new test covers faults 1 and 3; fault 2 (the grammar import) needs a dependency with a `grammar`, which compiler_tests lacks, so it was verified only by the issue's yaml probe
Found: none
Needs: none
Changelog: Fixed: a function option whose default calls into a dependency (its struct, or a field of one) is computed at build time, instead of being refused with NK1127 or stopping at run time.
Issue: wrong I7: the cause was not the hand-back in comptime_tree.nika alone; it was the dump's shapes (grammar_run.nika), the missing grammar import in the dependency's module, and the program ledger computing defaults without the dependencies' units (modules.rs own_ledger)
Owner: none
Comment: none
Friction: packages/yaml tests bounds and facade are red on develop's binary too (they run the repository's scripts), which cost a re-run on the old binary to clear
Disk freed: none (7.6G free); cache target/nikaia-project-tests 2.4G, new entries over 100 MB: rlib/df8bcfe6 1025 MB, rlib/af187e66 346 MB; slip: ran `git restore --staged .` after pre-push (nothing else was staged)
Reviewed: 4c664f53757f206a374df27bf0cb4d7bd2946661dea8e682d297db0ea2c2e49e
Pushed: local f8c23910c6eea2477e54801e6adb7e0a7ae67163
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
