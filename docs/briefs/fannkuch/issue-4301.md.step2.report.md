Result: done
Files: benches/game/fannkuch-redux/speed.nika
Commit: fannkuch-redux speed.nika: the tables of flips and turns computed at the build, n bounded by 16 on both paths
Body: `REVERSE` and `ROTATE` are `comptime` `Array[simd::Fixed[u8, 16], 16]` computed by one loop (`table`, ADR-311 D17), so the lookups need no `& simd::splat(15)` and `REVERSE[k]` is proved (ADR-377 D10); `if n < 1 || n > 16` stands before `fannkuch` and `fannkuch_bytes`. Counted (callgrind, n 10, per permutation): x86-64-v3 77.0 / 1.654 (`speed-unsafe.nika` 77.0 / 1.654 on the same HEAD), x86-64 181.5 (was 183.5). Output equal at n 7, 10 and 11.
Part: #4301
Changelog: Benchmarks - fannkuch-redux's safe speed.nika computes its tables at the build and counts what the unsafe program counted, 77.0 instructions a permutation at x86-64-v3, with no `unsafe`.
Reviewed: 56ddf4d5b5ffcf6563d4c89c6c8a38ac743ccaf5e5c8b8df55b6100a7ca4d88b
Pushed: local 6953faa0e4a96ee7e33a3316b71dcd8b4e82695b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
