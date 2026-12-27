Result: done
Files: crates/nikaia-std/src/compiler/check_simd.nika crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_core_places.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_simd.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_core_places.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs tests/compiler/tests/simd_made_where_it_stands.nika tests/compiler/tests/simd_made_where_it_stands.stdout tests/compiler/tests/simd_made_where_it_stands.bounds
Commit: a simd constructor takes its type from a field, a list, an argument, an assignment and a result (ADR-377 D3)
Part: #1806
Changelog: simd::splat, simd::load and simd::Fixed::from take their type from where they stand everywhere, not only from a typed let: a struct field, a Vec or Array of vectors, a parameter, an assigned place and a function's result (NK1245 before).
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local 118140635d5d7b66961b42b4673a9c1980490590
