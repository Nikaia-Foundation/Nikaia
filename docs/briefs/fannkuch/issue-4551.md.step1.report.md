Result: done
Files: crates/nikaia-std/src/simd.rs crates/unsafe/byte-blocks/src/lib.rs crates/unsafe/byte-blocks/README.md tests/compiler/tests/simd_sixteen_byte_lanes_stay_whole_in_a_loop.nika tests/compiler/tests/simd_sixteen_byte_lanes_stay_whole_in_a_loop.stdout
Commit: simd: sixteen byte lanes stay one vector, read whole and chosen by a constant
Body: A `simd::Fixed[u8, 16]` or `[i8, 16]` was held by LLVM as 16 separate bytes. SROA split its array because `one_register`'s TypeId test left the lane-by-lane fallback in the IR until after SROA ran, and because `byte_blocks`' SSE2 load built the register byte by byte, lanes were read with `self.0[i]` and copies went through `array::from_fn`. SLP then packed the two vectors fannkuch's flip loop carries (first, flip) into one 32-byte vector, taken apart and put back together at every turn. Now `Lane::BYTE` is a constant and every one-register choice is a `const` block, so the fallback never reaches LLVM. Arrays are converted whole (`Lane::bytes16`/`from_bytes16`, `byte_blocks::whole16`, `unsigned16`/`signed16`), `lane`, `splat` (`byte_blocks::splat16`, no memset), `from_bytes` and `lookup` read or write the 16 bytes at once, and the SSE2 load is one `_mm_loadu_si128`. Platform primitives per ADR-platform-layer-v1; Rust added, for #557 / #125: `splat16`, `whole16`, `unsigned16`, `signed16` and their dispatch. Callgrind, x86-64-v3, n 9: speed.nika in C #6's order 37,283,421 -> 24,060,200 Ir, today's order 23,378,909 -> 23,389,697; hash-table probe (200k inserts, 400k gets) x86-64 34,110,968 -> 33,881,615, x86-64-v3 32,942,312 -> 32,712,927.
Part: #4551
Changelog: `simd`: sixteen byte lanes stay one vector in a loop; fannkuch-redux with the next permutation before its flips counts 35 % fewer instructions.
Reviewed: 82a902554ee49f22b643fdd536958872414f0cc25709e3fbee9d5f923f9b1b24
Pushed: local 6eafbb1483ea857f80ba54202225ae31f347ac28
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
