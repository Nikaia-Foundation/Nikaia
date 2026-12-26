Result: done
Files: Cargo.lock crates/nikaia-std/Cargo.toml crates/nikaia-std/src/simd.rs crates/unsafe/float-lanes/Cargo.toml crates/unsafe/float-lanes/Cargo.lock crates/unsafe/float-lanes/README.md crates/unsafe/float-lanes/src/lib.rs tests/compiler/tests/simd_f64_lanes_answer_their_scalars_at_every_level.nika tests/compiler/tests/simd_f64_lanes_answer_their_scalars_at_every_level.stdout
Commit: simd: Fixed[f64, 4]'s + - * / as one AVX register, n-body 249.4 to 199.4 a step
Body: Attribution (callgrind, disassembly of main): the lowering is clean (proven reads, no checks); LLVM's SROA splits the loop-carried `[f64; 4]` p and v into scalar lanes, since every access of `Fixed` is one lane, and each step repacks and unpacks them (14 vunpcklpd, 9 vextractf128, 7 vinsertf128, 15 vshufpd, scalar vsqrtsd/vdivsd). New unsafe crate `crates/unsafe/float-lanes` (ADR-371 D2, ADR-218 pattern as low-bits): add/sub/mul/div of `[f64; 4]` as one vaddpd/vsubpd/vmulpd/vdivpd where the build has AVX; `Fixed`'s float ops reach it through a compile-time `dyn Any` type test, so the lanes stay one register; bit for bit the scalar (ADR-377 D9). Rust added for #557 / #125: the crate (about 60 lines), 15 lines in simd.rs. sqrt through `_mm256_sqrt_pd` was measured too and counts 201.4, so it stays lane-wise; calling through a `#[target_feature]` wrapper counts 203.4, so the safe function calls the intrinsic itself.
Fixes: #3857
Tests: game.nika -- n-body (2026-12-15, HEAD 90191a513 + this): speed.nika 249.4 -> 199.4 a step, output unchanged; safe row 0.91 -> 0.73, unsafe row 1.27 -> 1.02 (Rust #9 196.4); new simd_f64_lanes_answer_their_scalars_at_every_level both settings ok (an output-equality guard: it passes on the unfixed compiler too, and fails with float-lanes' add sabotaged to sub at x86-64-v3); float-lanes cargo test (plain and x86-64-v3), clippy (both), fmt, miri (SB, TB) green; cargo clippy --all-targets green, nikaia-std clippy at x86-64-v3 green; nikaia-std simd:: unit tests ok; pre-push green
Gate: green
Deviation: none
Changelog: n-body counts 1.02x the fastest Rust entry (was 1.27x): `simd::Fixed[f64, 4]`'s `+ - * /` are one AVX instruction each where the build has AVX, so LLVM keeps the lanes one register (new unsafe crate float-lanes, ADR-371 D2)
Issue: met I1-I13; the remaining 3 instructions a step (1.5 %) are no compiler cost: speed.nika's own fourth sqrt/div group of four (Rust #9 has three) and Rust #9's `_mm256_rsqrt_pd` approximation, which ADR-377 D9 refuses (lanes keep the scalar's bits)
Friction: none
Disk freed: target/nikaia-project-tests 1.5G, / 6.6G free (83 %), no new cache entry over 100 MB; scratch targets removed
Reviewed: c1a7af11ad93b371d8ec715c71a6d7a6b18bd483294d1561bf5727e0e995cbe9
Pushed: local 20f57c3f5f10590d0502f4016ffabd97a91a5ad0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
