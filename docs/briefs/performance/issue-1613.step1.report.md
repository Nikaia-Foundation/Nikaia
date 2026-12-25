Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/simd_made_in_a_method_argument.nika tests/compiler/tests/simd_made_in_a_method_argument.stdout tests/compiler/tests/simd_made_in_a_method_argument.bounds
Commit: a simd constructor takes its type from a method's parameter and from the left side of a ?? (ADR-377 D3)
Body: vs.push(simd::splat(1.5)) on a Vec[simd::Fixed[f64, 2]], vs.insert(0, ...) and a map's insert(k, simd::splat(...)) drew NK1245: check_core_arguments_bound (std methods) did not hand the parameter's type to the constructor as check_core_arguments_given (declared functions) does since 11814063. `opt ?? simd::splat(0.75)` drew NK1245 too; the checker now types it from the type the left side holds (check_core_ops_coalesce), and the emitter writes it bare in index::or (no .into(), which left its type open: rustc E0282, NK1343). Met building benches/game/spectral-norm/speed.nika (#1613).
Part: #1613
Changelog: simd::splat, simd::load and simd::Fixed::from take their type from a std method's parameter (`vs.push(simd::splat(0.0))`) and from the left side of a `??`, NK1245 before.
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local ef4e790c229fbef31968a4c344286f77599bc96d
