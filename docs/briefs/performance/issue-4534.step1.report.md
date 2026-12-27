Result: done
Files: crates/unsafe/byte-blocks/src/lib.rs crates/unsafe/byte-blocks/README.md tests/compiler/tests/simd_sixteen_byte_lanes_select_at_every_level.nika tests/compiler/tests/simd_sixteen_byte_lanes_select_at_every_level.stdout
Commit: simd: a select of sixteen byte lanes is one pblendvb where the CPU level has SSE4.1
Body: `select16` was and/andnot/or. Since 97c5decdfe builds a compare's mask by testing its bytes (which brc's hash table needs), LLVM sees through it to the compare and turned a select of a vector by its own sign into pmaxsb, pcmpgtb, pand and por. At x86-64-v2 and up it is now one `_mm_blendv_epi8`; the baseline is unchanged. Callgrind, x86-64-v3, fannkuch-redux speed.nika: n 9 28,814,427 -> 23,534,380 Ir, n 10 314,694,180 -> 252,814,782 (86.7 -> 69.7 a permutation); control: 97c5decdfe's one line put back alone, 23,547,667. A HashMap program (200k inserts, 400k gets, 100k removes) is the same: 39,247,334 and 39,247,353. Platform primitive per ADR-platform-layer-v1; Rust added, for #557 / #125: the SSE4.1 form of `sse2_bytes::select`.
Changelog: `simd::select` of sixteen byte lanes is one instruction from x86-64-v2 on; fannkuch-redux counts 20 % fewer instructions
Part: #4534
Tests: check-unsafe-crates.sh byte-blocks (Miri, both models) green, its unit tests at x86-64-v3 too; nikaia test --both-settings --filter simd_sixteen (5), simd_lookup (10) green; the new test passes before the fix as well, since only the count differs
Deviation: none
Found: none
Issue: complete
Gate: green
Reviewed: 4714c984798c9dbbfffeececd359fd6558350956e2224fa02a341e63a6f3748f
Pushed: local a98207bfdd7de7091e97bd1bb929eef3fa73493f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
