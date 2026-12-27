Result: done
Files: benches/game/reverse-complement/speed.nika benches/game/README.md
Commit: benches/game: reverse-complement for speed loads, looks up and stores sixteen letters at a time (ADR-377 D14)
Body: Two commits. 94192f6ec builds simd::store and store_be (checker in check_core_call/check_simd/check_arguments, prover in bounds_walk, emitter in emit_core_calls). It adds Rust under ADR-platform-layer-v1, for #557 / #125: the store primitives in simd.rs and the unsafe proven::array_mut. This commit moves speed.nika to load, lookup_or_zero, shuffle and store with each cut proved. game.nika prints the same md5 ce5a95c777fd3fe04a62294e69b231e9 for every program at both settings. Off-checks count on 2026-12-06 at 94192f6ec: x86-64-v3 10.1 -> 8.1 a letter (5.21x -> 4.20x Rust entry 1); x86-64 10.6 -> 20.7 (0.58 mispredicted), because lookup has no pshufb there. README rows, the program row and the stale paragraph are corrected.
Fixes: #3342
Tests: tests/compiler --filter simd_store, both settings: 3 passed (simd_store with .bounds: 24/24 proved and every store emitted as store_proven; simd_store_past_the_end_stops; simd_store_refused NK1139). All 3 fail on the unfixed compiler $NIKAIA_OLD. --filter simd: 13 passed. Issue probe prints 7 7 0. cargo test -p proven-index: 7 passed. clippy -D warnings clean. pre-push green.
Gate: green
Deviation: simd::load also reads a mut Vec[u8] and Array[u8, M], since D14's example loads and stores the same buffer. load_be (D11) is not built, so the store_be test checks the bytes and a swapped load (0x04030201) instead of load_be.
Found: `nikaia run filled.nika`, whole file `fn main() throws {\n\tlet b: Vec[u8] = Vec.filled(0 as u8, 4)\n\tprintln(f"{b.len()}")\n}`. The checker accepts it, and on 32bf753bb rustc then gives NK1343 "no method named `filled` found for fn item `fn() -> List<_> {List::<_>::new}`". It should be a checker refusal, as `Array.filled` is (NK1117): NK1343's help says the checker accepted what Rust refused. Suspected cause: static-method resolution on the type path `Vec` in the checker; scripts/where.nika on that lookup would settle it.
Needs: none
Changelog: simd::store and simd::store_be write a vector into a mutable Vec[u8] or Array[u8, M] (ADR-377 D14), and simd::load reads from them. The reverse-complement program for speed uses them and counts 8.1 instructions a letter at x86-64-v3, down from 10.1.
Issue: The probe uses forms that do not exist: print(a, b, c) is NK1101, simd::Fixed.splat is NK1245 (simd::splat works), and Vec.filled is not declared (it should be [0; 32]). Item 3's "a test against load_be" needs D11, which is not built.
Owner: none
Comment: none
Friction: A shuffle's indices must be written inline as constants: `let backwards = simd::Fixed::from([15, ...]); c.shuffle(backwards)` is NK1298. Char literals in a u8 vector table are NK1154 ("mixes a number and `scalar`"), so the tables are byte values with the letters in a comment, and nikaia fmt puts them one value per line.
Disk freed: none; target/nikaia-project-tests 2.9G, 8.4G free on /, no new cache entry over 100 MB
Reviewed: 845a3d35aea6779a2afda8c5290461be9f7576b87d6a8674ebc76a6c3deeba68
Pushed: local a5900e8be220532f995997a30a2f5ba17bdb81ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
