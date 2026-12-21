Result: done
Files: crates/nikaia-std/src/compiler/project_tests.nika crates/nikaia-std/src/compiler/lowered/project_tests.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/src/project.rs tests/compiler/tests/a_test_program_reaches_its_package_dependencies.nika tests/compiler/tests/a_test_program_reaches_its_package_dependencies.stdout
Commit: A test program tests/NAME.nika reaches its package's Nikaia dependencies (ADR-269 D22)
Body: project_tests_program_manifest and the new project_tests_program_toml carry the package's [dependencies] (Nikaia packages: path canonicalized, version as written; Rust crates stay out); ProjectTestsProgramHost::package_name becomes manifest.
Part: #2686
Reviewed: 1a02766a35e19abddf8da5623826f6679564e5b9e6af73b3076e6b959b275222
Pushed: local 89252e7f9d3c0c8c6c1728cd7963a9b575da8012
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
