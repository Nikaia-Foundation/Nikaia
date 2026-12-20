Result: done
Files: crates/nikaia-std/src/simd.rs crates/unsafe/byte-blocks/README.md crates/unsafe/byte-blocks/src/lib.rs tests/compiler/tests/simd_sixteen_byte_lanes_add_and_mask_as_their_scalars.nika tests/compiler/tests/simd_sixteen_byte_lanes_add_and_mask_as_their_scalars.stdout
Commit: simd: sixteen byte lanes add, subtract and mask in one register, as they compare
Body: `simd::Fixed[u8, 16]`'s `wrapping_add`, `wrapping_sub`, `saturating_add`, `saturating_sub` and `& | ^ !` (on `Fixed` and `Mask`) went lane by lane through `array::from_fn`, and LLVM sorted a loop-carried vector's lanes into groups it computed apart and blended back every turn. Traced: the issue's probe (project `[build.x86_64-linux] opt-level = 3, codegen-units = 1`, `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3`, callgrind at n 1e6 and 2e6, difference/1e6) counted 6.5 instructions a turn at b07d679d5 (loop: vpand, vpaddb, vpand, vpxor, vpblendvb, vpshufb), not the 11.5 the Found gave; now 3.25 (vpaddb, vpand, vpshufb, unrolled 8x), against the about 4 the issue expects; output unchanged (9 at n 1000). New platform primitive `byte_blocks::lanes16(a, b, Op, signed)` (ADR-platform-layer-v1): SSE2 on x86-64, NEON on aarch64, byte by byte elsewhere; simd.rs routes through it with `by_register` where `one_register` admits the vector (16 lanes of u8/i8). `wrapping_mul` stays lane by lane (SSE2 has no byte multiply). Rust added, for #557 / #125: `lanes16`, `Op`, `sse2_bytes::lanes`, `neon_bytes::lanes`, `by_register`.
Fixes: #4418
Pushed: local 2bbb62660355ecf21152fb88c0dfe12c06d761d4
Tests: new tests/compiler/tests/simd_sixteen_byte_lanes_add_and_mask_as_their_scalars (each routed op against the scalars and a carried loop) ok both settings, with simd_sixteen_byte_lanes_compare_as_their_scalars; it passes on the unfixed std too (a cost defect, no program output shows it; the callgrind count above is the evidence); check-unsafe-crates.sh byte-blocks green (Miri SB and TB); clippy x86_64 and aarch64 of byte-blocks, clippy nikaia-std; pre-push green
Gate: green
Deviation: the known-defect test of I5a was not written: the defect is a cost, and no program's output shows it before the fix; the new test pins the route's results instead
Found: none
Needs: none
Changelog: `simd`: sixteen byte lanes add, subtract (wrapping and saturating) and combine with `& | ^ !` in one register on x86-64 and aarch64; a loop carrying `v.wrapping_sub(ramp) & low` into `lookup` costs 3.25 instructions a turn, was 6.5.
Issue: wrong I5: the Found's figure of 11.5 instructions a turn and its output 1 were not what HEAD b07d679d5 gave (6.5 a turn, output 9), so the probe's printed result was not from a correct reference run
Owner: none
Comment: none
Friction: none
Disk freed: probe targets in the scratchpad; target/nikaia-project-tests 1.4G, / 37G free, no new entry over 100 MB
Reviewed: 19cbf5bd96de6e599da2c56816465812282de937c4e58259d63ccce58a3a8be3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
