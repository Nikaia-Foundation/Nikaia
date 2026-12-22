Result: done
Files: crates/nikaia-std/src/simd.rs crates/unsafe/byte-blocks/README.md crates/unsafe/byte-blocks/src/lib.rs tests/compiler/tests/simd_sixteen_byte_lanes_min_and_max_as_their_scalars.nika tests/compiler/tests/simd_sixteen_byte_lanes_min_and_max_as_their_scalars.stdout
Commit: simd: sixteen byte lanes take their least and greatest in one register, as they add and mask
Body: `simd::Fixed[u8, 16]`'s `min` and `max` went lane by lane through `array::from_fn`, and LLVM split a loop-carried vector into parts (vpermq, vextracti128, vinserti128, vpshufb) around the vpminub. Traced on 84998f2cc ($NIKAIA_OLD), project `[build.x86_64-linux] opt-level = 3, codegen-units = 1`, `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3`, callgrind: fannkuch-redux speed.nika with `simd::select(back.ge(above), ramp, back.min(low))` (both flips) counted 444,247,995 Ir at n 10 against 249,849,010 for HEAD's speed.nika; now 273,737,504 (75.4 a permutation against 68.9), same output at n 7 and 9 (228/16, 8629/30). The issue's settling check with `max`: a loop `v = turn.lookup(select(back.ge(above), ramp, back.max(ramp) & low))` cost 20.0 instructions a turn (n 1e6 vs 2e6), now 5.5; the same loop with `back.min(low)` was 4.5 before and after (LLVM kept that short loop whole), as with `& low`. New ops `byte_blocks::Op::Min`/`Max` in `lanes16` (ADR-platform-layer-v1): SSE2 `pminub`/`pmaxub` (signed by flipping the top bit, since `pminsb` is SSE4.1), NEON `vminq`/`vmaxq`, byte by byte elsewhere; `Fixed::min`/`max` route through `by_register`. Rust added, for #557 / #125: `Op::Min`, `Op::Max` and their arms in `lanes16`, `sse2_bytes::lanes`, `neon_bytes::lanes`. The signed arms are not reachable from Nikaia (no `i8`, Part I 2.2), kept for `one_register`'s i8 admission as the other ops are.
Fixes: #4463
Tests: new tests/compiler/tests/simd_sixteen_byte_lanes_min_and_max_as_their_scalars (min, max across 0/127/128/255 and a loop carrying min into lookup, against scalars) passes --both-settings with the other two simd_sixteen_byte_lanes tests; it does not fail on the unfixed tree (the defect is a cost, which no output shows; the callgrind figures in Body show it); check-unsafe-crates.sh byte-blocks (Miri) green; clippy -D warnings on byte-blocks and nikaia-std (x86-64) and byte-blocks for aarch64 green; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `simd`: sixteen byte lanes take `min` and `max` in one register on x86-64 and aarch64; fannkuch-redux's flip with `back.min(low)` in place of its select's `back` costs 75.4 instructions a permutation at x86-64-v3, was 122.5, and a loop carrying `max` 5.5 a turn, was 20.
Issue: wrong I5: the Found's figures (168.2 against 80.6 a permutation) were from an older speed.nika; at 84998f2cc the same change counts 122.5 against 68.9; wrong I7: the suspected cause held, but the settling check's `min` routed through `lanes16` alone was not the only shape: `max` costs more (20 against 4.5 a turn) and needed the same route
Comment: none
Friction: none
Disk freed: probe targets in the scratchpad; target/nikaia-project-tests 1.4G, disk 33G free, no new cache entry over 100 MB
Reviewed: 3ea92a149e48a11754f1bd45008cc2e677014886f98980ac3a6785cb84c0f0fe
Pushed: local 7f1c18c3768ebc19d62de6a223eb65b05326e920
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
