Result: done
Files: crates/nikaia-std/src/compiler/calls.nika crates/nikaia-std/src/compiler/emit_below.nika crates/nikaia-std/src/compiler/emit_calls.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_misc.nika crates/nikaia-std/src/compiler/parsed_tree.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/calls.rs crates/nikaia-std/src/compiler/lowered/emit_below.rs crates/nikaia-std/src/compiler/lowered/emit_calls.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_misc.rs crates/nikaia-std/src/compiler/lowered/parsed_tree.rs tests/compiler/tests/std_module_alias.nika tests/compiler/tests/std_module_alias.stdout tests/compiler/tests/a_package_tests_its_own_rust.stdout
Commit: An aliased std module (use std::process as p) resolves like its name
Body: Fixed at four sites: aliases_of (parsed_tree.nika) now records a two-segment std path's alias, which ends the checker's NK1245; callee_named (calls.nika) unaliases the name it is given, so throws/sync/touches see process::exit; call_can_fail (emit_calls.nika, 4 callers) unaliases, so p::exit gets its ?; emit_call_by_path (emit_core_args.nika) unaliases the module, so c::BTreeMap() lowers to a real path, not a rustc NK1343.
Fixes: #2612
Tests: new std_module_alias ok both settings, and it failed on the unfixed binary (ccba243df) with 4 NK1245; use_refused_twice_nk1338 ok; a_package_tests_its_own_rust re-blessed (see Deviation); pre-push green; cycle fixpoint clean; no Rust changed by hand, so no clippy
Gate: green
Deviation: a_package_tests_its_own_rust.stdout was re-blessed: its 'same name' step (use std::fs as words, beside a Rust mod words) is still refused by NK2507, but because the alias now resolves, the run also prints the follow-on errors NK1171 'words has no function twice' and NK2202 'calls fs::twice'.
Found: none
Needs: none
Changelog: Aliased std modules | `use std::process as p` makes `p::exit(2)` and `c::BTreeMap()` resolve, check, throw and lower like `process::exit(2)` and `collections::BTreeMap()`. They used to draw NK1245, a silent no-op exit or a rustc error (ADR-286 D12, ADR-140 D5).
Issue: complete; the cause was not named; it was aliases_of keeping only one-segment paths, plus three emit/analysis sites that resolved by the written name
Owner: none
Comment: none
Friction: none
Disk freed: target/nikaia-project-tests absent (0); / 15G free of 252G; no new cache entries over 100 MB
Reviewed: 78fee4ae3666cc6297700f498125f0bd67d57b454a5e2bf8bde235b1516aaab0
Pushed: local d11372a9c6884e1a89e9c2e37f10c5693d7c0515
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-29: auto-accepted (Result/Deviation as written)
