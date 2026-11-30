//! **SHA-256's compression of one 64-byte block with x86-64's SHA
//! extensions** (`sha256rnds2`, `sha256msg1`, `sha256msg2`), where the
//! build's CPU level has them (`--cpu=native` on such a machine; no named
//! x86-64 level has them; ADR-371 D2, D6).
//!
//! The caller is `nikaia-std`'s `hash::sha256_block_hardware`, a platform
//! primitive (ADR-platform-layer-v1), which calls [`block`] where `cfg` says
//! the build has the extensions. Whether a digest takes this path is decided
//! in Nikaia, by `target::has(target::Instruction::Sha256)` in a `comptime`:
//! nothing decides at run time.
//!
//! The `unsafe` is the call of the `#[target_feature]` function, which
//! `core::arch` asks for even where the build enables the features for every
//! function, and the unaligned loads and stores of the state and the block.
//! Every `unsafe` here, and the argument for it, is listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

/// SHA-256's compression of `block` into `state` (FIPS 180-4 6.2.2).
#[cfg(all(
    target_arch = "x86_64",
    target_feature = "sha",
    target_feature = "ssse3",
    target_feature = "sse4.1"
))]
#[inline(always)]
pub fn block(state: &mut [u32; 8], block: &[u8; 64]) {
    // SAFETY: the `cfg` above says the build enables every feature
    // `compress` lists, for every function.
    unsafe { compress(state, block) }
}

#[cfg(all(target_arch = "x86_64", any(test, target_feature = "sha")))]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

#[cfg(all(target_arch = "x86_64", any(test, target_feature = "sha")))]
#[target_feature(enable = "sha,sse2,ssse3,sse4.1")]
// Never inlined: the SHA instructions have only a legacy SSE encoding, and
// inside a caller that used 256-bit registers each of them would pay the
// AVX-SSE transition; the call boundary is where `vzeroupper` goes.
#[inline(never)]
fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    use core::arch::x86_64::*;
    let mask = _mm_set_epi64x(
        0x0C0D_0E0F_0809_0A0Bu64 as i64,
        0x0405_0607_0001_0203u64 as i64,
    );
    // SAFETY: both loads read 16 of the state's 32 bytes; `loadu` needs no
    // alignment.
    let (dcba, efgh) = unsafe {
        let sp = state.as_ptr().cast::<__m128i>();
        (_mm_loadu_si128(sp), _mm_loadu_si128(sp.add(1)))
    };
    let cdab = _mm_shuffle_epi32(dcba, 0xB1);
    let efgh = _mm_shuffle_epi32(efgh, 0x1B);
    let mut abef = _mm_alignr_epi8(cdab, efgh, 8);
    let mut cdgh = _mm_blend_epi16(efgh, cdab, 0xF0);
    let (abef_save, cdgh_save) = (abef, cdgh);
    // SAFETY: the four loads read the block's 64 bytes, 16 at a time.
    let mut w = unsafe {
        let dp = block.as_ptr().cast::<__m128i>();
        [
            _mm_shuffle_epi8(_mm_loadu_si128(dp), mask),
            _mm_shuffle_epi8(_mm_loadu_si128(dp.add(1)), mask),
            _mm_shuffle_epi8(_mm_loadu_si128(dp.add(2)), mask),
            _mm_shuffle_epi8(_mm_loadu_si128(dp.add(3)), mask),
        ]
    };
    for i in 0..16 {
        if i >= 4 {
            let t1 = _mm_sha256msg1_epu32(w[i % 4], w[(i + 1) % 4]);
            let t2 = _mm_alignr_epi8(w[(i + 3) % 4], w[(i + 2) % 4], 4);
            w[i % 4] = _mm_sha256msg2_epu32(_mm_add_epi32(t1, t2), w[(i + 3) % 4]);
        }
        let k = _mm_set_epi32(
            K[4 * i + 3] as i32,
            K[4 * i + 2] as i32,
            K[4 * i + 1] as i32,
            K[4 * i] as i32,
        );
        let t1 = _mm_add_epi32(w[i % 4], k);
        cdgh = _mm_sha256rnds2_epu32(cdgh, abef, t1);
        abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(t1, 0x0E));
    }
    abef = _mm_add_epi32(abef, abef_save);
    cdgh = _mm_add_epi32(cdgh, cdgh_save);
    let feba = _mm_shuffle_epi32(abef, 0x1B);
    let dchg = _mm_shuffle_epi32(cdgh, 0xB1);
    let dcba = _mm_blend_epi16(feba, dchg, 0xF0);
    let hgef = _mm_alignr_epi8(dchg, feba, 8);
    // SAFETY: both stores write 16 of the state's 32 bytes.
    unsafe {
        let sp = state.as_mut_ptr().cast::<__m128i>();
        _mm_storeu_si128(sp, dcba);
        _mm_storeu_si128(sp.add(1), hgef);
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    extern crate std;

    /// The definition (FIPS 180-4 6.2.2), a round at a time.
    fn slow(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for t in 0..16 {
            w[t] = u32::from_be_bytes(block[4 * t..4 * t + 4].try_into().unwrap());
        }
        for t in 16..64 {
            let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
            let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
            w[t] = w[t - 16]
                .wrapping_add(s0)
                .wrapping_add(w[t - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for (k, wt) in super::K.iter().zip(w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*k)
                .wrapping_add(wt);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    /// The instructions against the definition, where the host has them
    /// (older hosts skip it; the build's own path is the caller's).
    #[test]
    fn the_instructions_are_the_definition() {
        if !(std::is_x86_feature_detected!("sha")
            && std::is_x86_feature_detected!("ssse3")
            && std::is_x86_feature_detected!("sse4.1"))
        {
            return;
        }
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut fast = [
            0x6a09e667u32,
            0xbb67ae85,
            0x3c6ef372,
            0xa54ff53a,
            0x510e527f,
            0x9b05688c,
            0x1f83d9ab,
            0x5be0cd19,
        ];
        let mut want = fast;
        for _ in 0..1000 {
            let mut block = [0u8; 64];
            for b in block.iter_mut() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                *b = seed as u8;
            }
            // SAFETY: the host has every feature `compress` lists, checked above.
            unsafe { super::compress(&mut fast, &block) };
            slow(&mut want, &block);
            assert_eq!(fast, want);
        }
    }
}
