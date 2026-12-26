Result: done
Files: crates/nikaia-std/src/compiler/check_arith.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_members.nika crates/nikaia-std/src/compiler/check_simd.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arith.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_members.rs crates/nikaia-std/src/compiler/lowered/check_simd.rs crates/nikaia-std/src/simd.rs crates/nikaia-std/std.contracts crates/nikaia/tests/it/simd.rs tests/compiler/tests/simd_float_lanes.nika tests/compiler/tests/simd_float_lanes.stdout tests/compiler/tests/simd_float_lanes.bounds tests/compiler/tests/simd_float_lanes_refused.nika tests/compiler/tests/simd_float_lanes_refused.stderr tests/compiler/tests/a_bang_on_text_is_refused.stderr
Commit: std::simd: float lanes f32 and f64 with + - * /, sqrt, abs, sum (ADR-377 D9)
Part: #1806
Changelog: Float lanes in std::simd (#1806): Lanes[f32/f64] and Fixed[f32/f64, N] with + - * / between two vectors, sqrt, abs, min, max, comparisons, select, min_lane, max_lane, and on Fixed a pairwise sum(), each lane the scalar's bits; integer operations on float lanes and sqrt/abs/sum on integer lanes are NK1171, bit operators and % on float lanes NK1296, - on any vector and ! on float lanes NK1191.
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local 987e6576d33d4d4c4fe273ee999813339473bf98
