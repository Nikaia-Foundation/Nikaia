Result: done
Files: crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/simd.rs crates/nikaia-std/std.contracts docs/specification/10-nikaia-light.md tests/compiler/tests/simd_shuffle_with.nika tests/compiler/tests/simd_shuffle_with.stdout tests/compiler/tests/simd_shuffle_with_refused.nika tests/compiler/tests/simd_shuffle_with_refused.stderr
Commit: simd: a.shuffle_with(b, of) builds a Fixed from the lanes of two vectors, indices below 2N (ADR-377 D12); shuffle and shuffle_with on float lanes (D16)
Body: Two commits: check_simd.nika's nikaia fmt alone (HEAD was not fmt-clean in three hunks), then the feature. std.contracts declares simd::Fixed::shuffle_with; simd.rs implements it as a platform primitive (lane i is self[of[i]] below N, other[of[i]-N] from N on); check_simd.nika's a_shuffle_out_of_lanes checks shuffle_with's constant indices below 2N (NK1298, message names the 2N lanes of two vectors) and check_simd_integer_only no longer lists shuffle, so shuffle and shuffle_with are offered on f32/f64 lanes (D16). Rust added: one platform method in crates/nikaia-std/src/simd.rs (ADR-platform-layer-v1), for #557 / #125.
Fixes: #3059
Tests: simd_shuffle_with (u32x4 prints 11 12 13 20, u8x16 alignr 4..<20, f64x4 [1,0,7,6] prints 2 1 8 7, f64 shuffle) and simd_shuffle_with_refused (index 8 on Fixed[u32, 4] is NK1298) pass --both-settings; both fail on $NIKAIA_OLD (NK1171 no method shuffle_with); all 19 simd_ tests green both settings; clippy, cargo fmt, pre-push (expectations 891) green
Gate: green
Deviation: the shuffle_with sentence went into Part I's simd paragraph (10-nikaia-light.md), where shuffle is specified, not Part II, which has no simd section
Found: none
Needs: none
Changelog: simd::Fixed gains a.shuffle_with(b, of): a vector from the lanes of two by constant indices below 2N (NK1298 from 2N on); shuffle and shuffle_with also work on f32 and f64 lanes (ADR-377 D12, D16)
Issue: wrong I2: To build 4 names Part II's simd section, but simd is specified in Part I (10-nikaia-light.md)
Friction: none
Disk freed: none; target/nikaia-project-tests 930M, / 37G free
Reviewed: 640277460fea3d684698d7addd88271a9bb970f9e14c6d18b718e222ebe8fb77
Pushed: local 2845a29e29218d889e52c2ff8568cd32e25f1cbc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
