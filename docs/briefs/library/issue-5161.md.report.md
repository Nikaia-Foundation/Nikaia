Result: done
Files: tests/compiler/tests/known/a_packages_own_test_calls_its_private_generics.nika tests/compiler/tests/known/a_packages_own_test_calls_its_private_generics.stdout tests/compiler/tests/a_packages_own_test_calls_its_private_generics.nika tests/compiler/tests/a_packages_own_test_calls_its_private_generics.stdout crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/grammar_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/project_tests.nika crates/nikaia/src/modules.rs crates/nikaia/src/parser/mod.rs crates/nikaia/src/project.rs tests/compiler/tests/private_names_only_for_own_tests.nika tests/compiler/tests/private_names_only_for_own_tests.stdout 
Commit: A package's own test calls the private generics the package copies for a type
Fixes: #5161
Changelog: A package's own test programs call its private generics that are copied for a type (ADR-403 D1): an entry that takes types of a private grammar (`lib::Priv::read[i64](text)`), a private function that hands its type to one, and a private function that walks a type's shape. Any private name in such a test also builds with no kept lowering (`NIKAIA_NO_CACHE=1`), where the build's rustc step refused it as NK1110.
Gate: green
Reviewed: 3eda701c5d19b651eaa2db3936cade40abef01f0e37d85b8eae81aab7caf2058
Pushed: local 58fac9f730285715f47280d783375a4221490297
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
Supervisor: 2026-12-25: accepted; the run was cut at its time limit after its report, its last change (a private method on a value) was checked and committed by the supervisor.
