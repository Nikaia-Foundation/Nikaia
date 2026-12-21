Result: done
Files: crates/nikaia-std/src/simd.rs crates/unsafe/byte-blocks/src/lib.rs crates/unsafe/byte-blocks/README.md tests/compiler/tests/simd_sixteen_byte_lanes_compare_as_their_scalars.nika tests/compiler/tests/simd_sixteen_byte_lanes_compare_as_their_scalars.stdout
Commit: simd: sixteen byte lanes compare and select in one register, a mask of them read four bits a lane on aarch64
Body: `simd::Fixed` holds its lanes in an array, and LLVM split a loop-carried `Fixed[u8, 16]` into parts and rebuilt it every turn: fannkuch's vector counts cost 175 instructions a permutation against 66.8 for the same algorithm in plain Rust; `select` went through `array::from_fn`, left a call. Now 16 lanes of `u8` or `i8` compare and select through `byte_blocks::compare16`/`select16`, platform primitives (ADR-platform-layer-v1): SSE2 on x86-64, NEON on aarch64, byte by byte elsewhere; the SSE2 register is built byte by byte, since a 16-byte load of a `splat` (a memset) cost a multiply and a broadcast of 8 bytes. On aarch64, which has no `pmovmskb`, a mask of 16 byte lanes reads `first`, `last`, `any`, `count` and `positions` through `nibbles16` (NEON `shrn`, four bits a lane). `select`'s general path is a loop. Hash-table probe (200k inserts, 400k gets): x86-64 39,314,951 -> 39,318,793 Ir, x86-64-v3 36,827,931 -> 36,827,253, aarch64 45,248,014 -> 32,448,876 guest instructions (qemu -one-insn-per-tb trace). Rust added, for #557 / #125: the two primitives, `nibbles16`, and their dispatch in simd.rs.
Part: #4302
Changelog: `simd`: sixteen byte lanes compare, select and read their mask in one register on x86-64 and aarch64; the hash table's probes on aarch64 cost 28 % fewer instructions.
Tests: simd_sixteen_byte_lanes_compare_as_their_scalars (new; same output at x86-64, x86-64-v3, aarch64 under qemu and with HEAD's std: it guards the meaning, the cost is the measured figure); `nikaia test --both-settings --filter simd` 28 passed; check-unsafe-crates.sh byte-blocks (Miri both models) and `cargo +nightly miri test --target aarch64-unknown-linux-gnu` ok; clippy x86 and aarch64 clean; pre-push green.
Gate: green
Reviewed: 68e20bb113f42df59452f6b003682b891f11b92af2b5661938b0cd48e0f46394
Pushed: local bcfa6cd2b36134c85d1bebc422e41bea18cf06bb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
