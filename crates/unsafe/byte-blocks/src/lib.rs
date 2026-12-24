//! **Which bytes of a 64-byte block, or of half of one, belong to a set**,
//! one bit a byte, at the vector width the build's CPU level allows
//! ([ADR-375](../../../docs/specification/adr/adr-375.md) D1,
//! [ADR-002](../../../docs/specification/adr/adr-002.md) D6).
//!
//! The caller is `nikaia-std`'s `bytes::ByteSet`, which reads a buffer block
//! by block and hands each block here. The width is chosen by `cfg`, never at
//! run time:
//!
//! * AVX2 (`target_feature = "avx2"`, `--cpu=x86-64-v3`): two 32-byte
//!   compares a block;
//! * SSE2, x86-64's baseline: four 16-byte compares a block;
//! * any other target: eight 8-byte words a block.
//!
//! A set of one to three bytes is compared directly, one compare a member. A larger one is a
//! *shufti* lookup ([`Tables`]): a table over the low four bits and one over
//! the high four, and a byte is in the set where the two rows it picks share a
//! bit. That takes a byte shuffle (SSSE3, in AVX2 too); where the build has
//! none, the set's 256-bit map is read a byte at a time.
//!
//! The `unsafe` is the intrinsics: `core::arch` asks for it at every call from
//! a function that does not list the feature, even where the build enables it
//! for every function. Every `unsafe` here, and the argument for it, is listed
//! in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

/// How many bytes one mask covers: one bit a byte of a `u64`.
pub const BLOCK: usize = 64;

/// Half a block: a search that expects its next hit soon compares these
/// first, at half the cost of a block.
pub const HALF: usize = BLOCK / 2;

/// **A set of bytes as the lookup of a larger set reads it.**
///
/// Each high nibble picks a row of low nibbles. Every distinct row takes a bit:
/// `low[l]` holds the bits of the rows with `l` in them, `high[h]` the bit of
/// `h`'s row, and `x` is in the set where `low[x & 15] & high[x >> 4] != 0`. A
/// set whose high nibbles show more than eight distinct rows does not fit one
/// table pair; it takes a second (`two`), and with 16 high nibbles two pairs
/// fit every set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tables {
    low: [[u8; 16]; 2],
    high: [[u8; 16]; 2],
    two: bool,
    map: [u64; 4],
}

impl Tables {
    /// The tables of the set whose members are the bits of `map`: byte `b` is
    /// bit `b % 64` of `map[b / 64]`.
    pub fn new(map: [u64; 4]) -> Tables {
        let mut rows = [0u16; 16];
        for b in 0..=255u8 {
            if map[usize::from(b >> 6)] >> (b & 63) & 1 == 1 {
                rows[usize::from(b >> 4)] |= 1 << (b & 15);
            }
        }
        let mut distinct = [0u16; 16];
        let mut count = 0;
        for &row in &rows {
            if row != 0 && !distinct[..count].contains(&row) {
                distinct[count] = row;
                count += 1;
            }
        }
        let mut low = [[0u8; 16]; 2];
        let mut high = [[0u8; 16]; 2];
        for (bucket, &row) in distinct[..count].iter().enumerate() {
            let pair = bucket / 8;
            let bit = 1u8 << (bucket % 8);
            for nibble in 0..16 {
                if row >> nibble & 1 == 1 {
                    low[pair][nibble] |= bit;
                }
                if rows[nibble] == row {
                    high[pair][nibble] |= bit;
                }
            }
        }
        Tables {
            low,
            high,
            two: count > 8,
            map,
        }
    }

    /// Whether `byte` is in the set.
    #[inline(always)]
    pub fn contains(&self, byte: u8) -> bool {
        self.map[usize::from(byte >> 6)] >> (byte & 63) & 1 == 1
    }
}

/// **The bytes of `block` equal to one of `few`**: bit `i` where `block[i]`
/// is. One compare a member, so a set of one or two pays for no third; meant
/// for one to three members (none gives `0`). `block` is a whole block or
/// half of one ([`HALF`]).
#[inline(always)]
pub fn any_of<const L: usize, const N: usize>(block: &[u8; L], few: [u8; N]) -> u64 {
    const { assert!(L == BLOCK || L == HALF) };
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    // SAFETY: the build enables AVX2 for every function (`cfg`).
    return unsafe { avx2::any(block, few) };
    #[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
    // SAFETY: SSE2 is x86-64's baseline (`cfg`).
    return unsafe { sse2::any(block, few) };
    #[cfg(not(target_arch = "x86_64"))]
    return by_words(block, few);
}

/// **The bytes of `block` in a set held at run time**: the first `n` of
/// `few` compared directly where `n` is one to three, else the set `tables`
/// holds. One function for every way, so that under AVX2 the way is chosen
/// per 32-byte part and one `vpmovmskb` makes the mask: with a mask made in
/// each way and the ways joined after, LLVM joined them as vectors of single
/// bits and spilled the mask bit by bit (#780).
#[inline(always)]
pub fn few_or_tables<const L: usize>(
    block: &[u8; L],
    few: [u8; 3],
    n: usize,
    tables: &Tables,
) -> u64 {
    const { assert!(L == BLOCK || L == HALF) };
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    // SAFETY: the build enables AVX2 for every function (`cfg`).
    return unsafe { avx2::few_or_tables(block, few, n, tables) };
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    match n {
        1 => any_of(block, [few[0]]),
        2 => any_of(block, [few[0], few[1]]),
        3 => any_of(block, few),
        _ => in_tables(block, tables),
    }
}

/// **The bytes of `lanes` whose top bit is set**: bit `i` where `lanes[i]`
/// is at least 128, as a vector compare leaves a lane that holds. `L` is 16,
/// 32 or 64.
#[inline(always)]
pub fn high_bits<const L: usize>(lanes: &[u8; L]) -> u64 {
    const { assert!(L == 16 || L == 32 || L == 64) };
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    if L % 32 == 0 {
        // SAFETY: the build enables AVX2 for every function (`cfg`).
        return unsafe { avx2::high(lanes) };
    }
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline.
    return unsafe { sse2_high(lanes) };
    #[cfg(not(target_arch = "x86_64"))]
    {
        let mut bits = 0u64;
        for (i, &b) in lanes.iter().enumerate() {
            bits |= u64::from(b >> 7) << i;
        }
        bits
    }
}

/// **The bytes of `table` that `idx` names** ([ADR-377](../../../docs/specification/adr/adr-377.md)
/// D10): byte `i` is `table[idx[i]]` where `idx[i]` is below `L`. Where it is
/// `L` or more the byte is 0 when `zero` holds, and else either 0 or some byte
/// of `table` (the caller has proved every index below `L`, and one `pshufb`
/// a 16 bytes is all the lookup costs then). `L` is 16, 32 or 64: SSSE3's
/// `pshufb`, one a table part, where the build has it; on aarch64 NEON's
/// `tbl` over one, two or four registers, which answers 0 past the table
/// itself (ADR-377 D10); byte by byte elsewhere, each index past the table
/// answering 0 where `zero` is set.
#[inline(always)]
pub fn lookup<const L: usize>(table: &[u8; L], idx: &[u8; L], zero: bool) -> [u8; L] {
    const { assert!(L == 16 || L == 32 || L == 64) };
    #[cfg(all(target_arch = "x86_64", target_feature = "ssse3"))]
    // SAFETY: the build enables SSSE3 for every function (`cfg`).
    return unsafe { ssse3::lookup(table, idx, zero) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        // `tbl` answers 0 for every index past the table: `zero` or not.
        let _ = zero;
        // SAFETY: the build enables NEON for every function (`cfg`).
        unsafe { neon::lookup(table, idx) }
    }
    #[cfg(not(any(
        all(target_arch = "x86_64", target_feature = "ssse3"),
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        if zero {
            core::array::from_fn(|i| table.get(usize::from(idx[i])).copied().unwrap_or(0))
        } else {
            // Every index is below `L`, a power of two: the mask keeps it and
            // spares the bounds check.
            core::array::from_fn(|i| table[usize::from(idx[i]) & (L - 1)])
        }
    }
}

/// [`lookup`] a `pshufb` a 16 bytes of the table.
#[cfg(all(target_arch = "x86_64", target_feature = "ssse3"))]
mod ssse3 {
    use core::arch::x86_64::*;

    #[inline]
    #[target_feature(enable = "ssse3")]
    pub(super) fn lookup<const L: usize>(table: &[u8; L], idx: &[u8; L], zero: bool) -> [u8; L] {
        // SAFETY: the load reads the 16 bytes of `part`, unaligned.
        let load = |part: &[u8; 16]| unsafe { _mm_loadu_si128(part.as_ptr().cast::<__m128i>()) };
        let parts = table.as_chunks::<16>().0;
        let mut out = [0u8; L];
        for (into, at) in out
            .as_chunks_mut::<16>()
            .0
            .iter_mut()
            .zip(idx.as_chunks::<16>().0)
        {
            let v = load(at);
            let picked = if L == 16 && !zero {
                // An index below 16 is the byte it names.
                _mm_shuffle_epi8(load(&parts[0]), v)
            } else {
                // Part `p` answers the indices from `16 p` to `16 p + 15`:
                // the index less `16 p`, saturated up by `0x70`, keeps its
                // low four bits there and has bit 7 set everywhere else, so
                // `pshufb` answers 0 there. An index below `16 p` wraps round
                // to 208 or more, which the saturation takes to 255.
                let mut any = _mm_setzero_si128();
                for (p, part) in parts.iter().enumerate() {
                    let local = _mm_sub_epi8(v, _mm_set1_epi8((16 * p) as i8));
                    let index = _mm_adds_epu8(local, _mm_set1_epi8(0x70));
                    any = _mm_or_si128(any, _mm_shuffle_epi8(load(part), index));
                }
                any
            };
            // SAFETY: the store writes the 16 bytes of `into`, unaligned.
            unsafe { _mm_storeu_si128(into.as_mut_ptr().cast::<__m128i>(), picked) };
        }
        out
    }
}

/// [`lookup`] a `tbl` a 16 bytes of the indices, over the whole table: one,
/// two or four registers.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod neon {
    use core::arch::aarch64::*;

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn lookup<const L: usize>(table: &[u8; L], idx: &[u8; L]) -> [u8; L] {
        // SAFETY: the load reads the 16 bytes of `part`, unaligned.
        let load = |part: &[u8; 16]| unsafe { vld1q_u8(part.as_ptr()) };
        let parts = table.as_chunks::<16>().0;
        let mut out = [0u8; L];
        for (into, at) in out
            .as_chunks_mut::<16>()
            .0
            .iter_mut()
            .zip(idx.as_chunks::<16>().0)
        {
            let v = load(at);
            let picked = match L {
                16 => vqtbl1q_u8(load(&parts[0]), v),
                32 => vqtbl2q_u8(uint8x16x2_t(load(&parts[0]), load(&parts[1])), v),
                _ => vqtbl4q_u8(
                    uint8x16x4_t(
                        load(&parts[0]),
                        load(&parts[1]),
                        load(&parts[2]),
                        load(&parts[3]),
                    ),
                    v,
                ),
            };
            // SAFETY: the store writes the 16 bytes of `into`, unaligned.
            unsafe { vst1q_u8(into.as_mut_ptr(), picked) };
        }
        out
    }
}

/// [`high_bits`] 16 bytes a `pmovmskb`.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "sse2")]
fn sse2_high<const L: usize>(lanes: &[u8; L]) -> u64 {
    use core::arch::x86_64::*;
    let mut mask = 0u64;
    for (i, part) in lanes.as_chunks::<16>().0.iter().enumerate() {
        // SAFETY: the load reads the 16 bytes of `part`, unaligned.
        let v = unsafe { _mm_loadu_si128(part.as_ptr().cast::<__m128i>()) };
        mask |= u64::from(_mm_movemask_epi8(v) as u16) << (16 * i);
    }
    mask
}

/// **The bytes of `block` in the set `tables` holds**: bit `i` where
/// `block[i]` is. `block` is a whole block or half of one ([`HALF`]).
#[inline(always)]
pub fn in_tables<const L: usize>(block: &[u8; L], tables: &Tables) -> u64 {
    const { assert!(L == BLOCK || L == HALF) };
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    // SAFETY: the build enables AVX2 for every function (`cfg`).
    return unsafe { avx2::tables(block, tables) };
    #[cfg(all(
        target_arch = "x86_64",
        target_feature = "ssse3",
        not(target_feature = "avx2")
    ))]
    // SAFETY: the build enables SSSE3 for every function (`cfg`).
    return unsafe { sse2::tables(block, tables) };
    #[cfg(not(all(target_arch = "x86_64", target_feature = "ssse3")))]
    return by_map(block, tables);
}

/// The bytes of `block` in the set, a byte at a time through its map: the
/// way without a byte shuffle, and the reference the others are tested
/// against.
#[inline(always)]
pub fn by_map<const L: usize>(block: &[u8; L], tables: &Tables) -> u64 {
    const { assert!(L <= BLOCK) };
    // A copy of the map: the loop reads it at a computed index, and a read
    // into the caller's `Tables` at one would keep the whole struct around
    // it (a search's iterator) in memory.
    let map = tables.map;
    let mut mask = 0u64;
    for (i, &b) in block.iter().enumerate() {
        mask |= (map[usize::from(b >> 6)] >> (b & 63) & 1) << i;
    }
    mask
}

/// The bytes of `block` equal to one of `few`, eight bytes a word: a byte
/// equal to a member leaves a zero byte behind `^`, which is found exactly.
#[inline(always)]
pub fn by_words<const L: usize, const N: usize>(block: &[u8; L], few: [u8; N]) -> u64 {
    const { assert!(L == BLOCK || L == HALF) };
    const LOW7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const ONES: u64 = 0x0101_0101_0101_0101;
    let zero = |v: u64| !(((v & LOW7).wrapping_add(LOW7)) | v | LOW7);
    let splat = few.map(|b| ONES.wrapping_mul(u64::from(b)));
    let mut mask = 0u64;
    for (w, chunk) in block.as_chunks::<8>().0.iter().enumerate() {
        let v = u64::from_le_bytes(*chunk);
        let hits = splat.iter().fold(0, |hits, &s| hits | zero(v ^ s));
        // The high bit of byte `i` to bit `i`: no two partial products
        // meet, so nothing carries.
        let packed = ((hits >> 7).wrapping_mul(0x0102_0408_1020_4080)) >> 56;
        mask |= packed << (8 * w);
    }
    mask
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod avx2 {
    use super::Tables;
    use core::arch::x86_64::*;

    /// The block's bits, 32 bytes a compare: `each` makes the compare of one
    /// 32-byte part, a byte of all ones where it is in the set.
    #[inline]
    #[target_feature(enable = "avx2")]
    fn bits<const L: usize>(block: &[u8; L], each: impl Fn(__m256i) -> __m256i) -> u64 {
        let mut mask = 0u64;
        for (i, part) in block.as_chunks::<32>().0.iter().enumerate() {
            // SAFETY: the load reads the 32 bytes of `part`, unaligned.
            let v = unsafe { _mm256_loadu_si256(part.as_ptr().cast::<__m256i>()) };
            mask |= u64::from(_mm256_movemask_epi8(each(v)) as u32) << (32 * i);
        }
        mask
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn high<const L: usize>(lanes: &[u8; L]) -> u64 {
        bits(lanes, |v| v)
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn any<const L: usize, const N: usize>(block: &[u8; L], few: [u8; N]) -> u64 {
        let splat = few.map(|m| _mm256_set1_epi8(m as i8));
        bits(block, |v| {
            let mut hits = _mm256_setzero_si256();
            for s in splat {
                hits = _mm256_or_si256(hits, _mm256_cmpeq_epi8(v, s));
            }
            hits
        })
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    fn table(t: &[u8; 16]) -> __m256i {
        // SAFETY: the load reads the 16 bytes of `t`, unaligned.
        _mm256_broadcastsi128_si256(unsafe { _mm_loadu_si128(t.as_ptr().cast::<__m128i>()) })
    }

    /// [`super::few_or_tables`]: the bytes in the set, a byte of all ones
    /// each, chosen per part, then one mask.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn few_or_tables<const L: usize>(
        block: &[u8; L],
        few: [u8; 3],
        n: usize,
        tables: &Tables,
    ) -> u64 {
        let splat = few.map(|m| _mm256_set1_epi8(m as i8));
        let nibble = _mm256_set1_epi8(0x0f);
        bits(block, |v| match n {
            1 => _mm256_cmpeq_epi8(v, splat[0]),
            2 => _mm256_or_si256(
                _mm256_cmpeq_epi8(v, splat[0]),
                _mm256_cmpeq_epi8(v, splat[1]),
            ),
            3 => _mm256_or_si256(
                _mm256_or_si256(
                    _mm256_cmpeq_epi8(v, splat[0]),
                    _mm256_cmpeq_epi8(v, splat[1]),
                ),
                _mm256_cmpeq_epi8(v, splat[2]),
            ),
            _ => {
                let lo = _mm256_and_si256(v, nibble);
                let hi = _mm256_and_si256(_mm256_srli_epi16(v, 4), nibble);
                let pair = |p: usize| {
                    _mm256_and_si256(
                        _mm256_shuffle_epi8(table(&tables.low[p]), lo),
                        _mm256_shuffle_epi8(table(&tables.high[p]), hi),
                    )
                };
                let mut hits = pair(0);
                if tables.two {
                    hits = _mm256_or_si256(hits, pair(1));
                }
                // Outside the set where no table bit is left; inverted.
                _mm256_xor_si256(
                    _mm256_cmpeq_epi8(hits, _mm256_setzero_si256()),
                    _mm256_set1_epi8(-1),
                )
            }
        })
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn tables<const L: usize>(block: &[u8; L], tables: &Tables) -> u64 {
        let nibble = _mm256_set1_epi8(0x0f);
        let lookup = |v: __m256i| {
            let lo = _mm256_and_si256(v, nibble);
            let hi = _mm256_and_si256(_mm256_srli_epi16(v, 4), nibble);
            let pair = |p: usize| {
                _mm256_and_si256(
                    _mm256_shuffle_epi8(table(&tables.low[p]), lo),
                    _mm256_shuffle_epi8(table(&tables.high[p]), hi),
                )
            };
            let mut hits = pair(0);
            if tables.two {
                hits = _mm256_or_si256(hits, pair(1));
            }
            _mm256_cmpeq_epi8(hits, _mm256_setzero_si256())
        };
        // The compare finds the bytes outside the set; the bits past `L`
        // stay clear.
        !bits(block, lookup) & (u64::MAX >> (64 - L))
    }
}

#[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
mod sse2 {
    use core::arch::x86_64::*;

    /// The block's bits, 16 bytes a compare: `each` makes the compare of one
    /// 16-byte part, a byte of all ones where it is in the set.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn bits<const L: usize>(block: &[u8; L], each: impl Fn(__m128i) -> __m128i) -> u64 {
        let mut mask = 0u64;
        for (i, part) in block.as_chunks::<16>().0.iter().enumerate() {
            // SAFETY: the load reads the 16 bytes of `part`, unaligned.
            let v = unsafe { _mm_loadu_si128(part.as_ptr().cast::<__m128i>()) };
            mask |= u64::from(_mm_movemask_epi8(each(v)) as u16) << (16 * i);
        }
        mask
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn any<const L: usize, const N: usize>(block: &[u8; L], few: [u8; N]) -> u64 {
        let splat = few.map(|m| _mm_set1_epi8(m as i8));
        bits(block, |v| {
            let mut hits = _mm_setzero_si128();
            for s in splat {
                hits = _mm_or_si128(hits, _mm_cmpeq_epi8(v, s));
            }
            hits
        })
    }

    #[cfg(target_feature = "ssse3")]
    #[inline]
    #[target_feature(enable = "ssse3")]
    pub(super) fn tables<const L: usize>(block: &[u8; L], tables: &super::Tables) -> u64 {
        // SAFETY: the load reads the 16 bytes of `t`, unaligned.
        let table = |t: &[u8; 16]| unsafe { _mm_loadu_si128(t.as_ptr().cast::<__m128i>()) };
        let nibble = _mm_set1_epi8(0x0f);
        let lookup = |v: __m128i| {
            let lo = _mm_and_si128(v, nibble);
            let hi = _mm_and_si128(_mm_srli_epi16(v, 4), nibble);
            let pair = |p: usize| {
                _mm_and_si128(
                    _mm_shuffle_epi8(table(&tables.low[p]), lo),
                    _mm_shuffle_epi8(table(&tables.high[p]), hi),
                )
            };
            let mut hits = pair(0);
            if tables.two {
                hits = _mm_or_si128(hits, pair(1));
            }
            _mm_cmpeq_epi8(hits, _mm_setzero_si128())
        };
        !bits(block, lookup) & (u64::MAX >> (64 - L))
    }
}

/// **How two bytes compare** for [`compare16`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// **Each byte of `a` against the byte of `b` beside it** (ADR-377 D5): 255
/// where `order` holds, 0 where it does not, the bytes read as `i8` where
/// `signed` holds and as `u8` where not. 16 bytes held in one register and
/// compared there, SSE2 on x86-64 and NEON on aarch64; byte by byte
/// elsewhere. A compare written over the lanes of an array leaves LLVM free
/// to split a loop-carried vector into parts and put it back together at
/// every turn (#4302).
#[inline(always)]
pub fn compare16(a: &[u8; 16], b: &[u8; 16], order: Order, signed: bool) -> [u8; 16] {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline.
    return unsafe { sse2_bytes::compare(a, b, order, signed) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::compare(a, b, order, signed) };
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    core::array::from_fn(|i| {
        let (x, y) = if signed {
            (i16::from(a[i] as i8), i16::from(b[i] as i8))
        } else {
            (i16::from(a[i]), i16::from(b[i]))
        };
        let holds = match order {
            Order::Eq => x == y,
            Order::Ne => x != y,
            Order::Lt => x < y,
            Order::Le => x <= y,
            Order::Gt => x > y,
            Order::Ge => x >= y,
        };
        if holds { 255 } else { 0 }
    })
}

/// **`a`'s byte where `mask`'s is 255, `b`'s where it is 0**, each mask
/// byte one a compare wrote: 16 bytes in one register, as [`compare16`].
#[inline(always)]
pub fn select16(mask: &[u8; 16], a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline, and the SSE4.1 one is there only
    // where the build enables it for every function (`cfg`).
    return unsafe { sse2_bytes::select(mask, a, b) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::select(mask, a, b) };
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    core::array::from_fn(|i| (a[i] & mask[i]) | (b[i] & !mask[i]))
}

/// **Sixteen bytes `x`**, made in one register (SSE2 on x86-64, NEON on
/// aarch64): an array `[x; 16]` is a `memset`, which a 16-byte load of it
/// takes as a multiply of `x` by `0x0101…` and a broadcast of 8 bytes.
#[inline(always)]
pub fn splat16(x: u8) -> [u8; 16] {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline.
    return unsafe { sse2_bytes::splat(x) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::splat(x) };
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    [x; 16]
}

/// **The 16 bytes of `b`, read and written whole**, through one register
/// (SSE2 on x86-64, NEON on aarch64). One 16-byte load of an array keeps it
/// whole: LLVM splits an array that is only copied and read or written byte
/// by byte into its bytes, and a loop then carries them as 16 values its
/// SLP pass packs anew, a pair of them into one 32-byte vector taken apart
/// at every turn (#4551).
#[inline(always)]
pub fn whole16(b: &[u8; 16]) -> [u8; 16] {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline.
    return unsafe { sse2_bytes::whole(b) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::whole(b) };
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    *b
}

/// **The 16 bytes of `b` read as `u8`**, read whole as [`whole16`] reads
/// them: a copy byte by byte leaves LLVM holding the array as 16 bytes
/// apart (#4551).
#[inline(always)]
pub fn unsigned16(b: &[i8; 16]) -> [u8; 16] {
    // SAFETY: `[i8; 16]` and `[u8; 16]` have the same size and alignment,
    // and every bit pattern is a valid value of both.
    whole16(unsafe { &*core::ptr::from_ref(b).cast::<[u8; 16]>() })
}

/// **The 16 bytes of `b` read as `i8`**, copied whole, as [`unsigned16`].
#[inline(always)]
pub fn signed16(b: [u8; 16]) -> [i8; 16] {
    // SAFETY: as for `unsigned16`.
    unsafe { core::mem::transmute::<[u8; 16], [i8; 16]>(b) }
}

/// **What [`lanes16`] does to two bytes beside each other.**
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    /// The sum, wrapping.
    Add,
    /// The difference, wrapping.
    Sub,
    /// The sum, held at the type's least and greatest value.
    AddSaturating,
    /// The difference, held at the type's least and greatest value.
    SubSaturating,
    And,
    Or,
    Xor,
    /// The smaller, as `i8` or `u8`.
    Min,
    /// The larger, as `i8` or `u8`.
    Max,
}

/// **Each byte of `a` with the byte of `b` beside it** by `op`, the bytes
/// read as `i8` where `signed` holds and as `u8` where not (only the
/// saturating ops, `Min` and `Max` tell them apart): 16 bytes in one register, as
/// [`compare16`]. Written over the lanes of an array, LLVM sorts a
/// loop-carried vector's lanes into groups it computes apart and blends back
/// together at every turn (#4418).
#[inline(always)]
pub fn lanes16(a: &[u8; 16], b: &[u8; 16], op: Op, signed: bool) -> [u8; 16] {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE2 is x86-64's baseline.
    return unsafe { sse2_bytes::lanes(a, b, op, signed) };
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::lanes(a, b, op, signed) };
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    core::array::from_fn(|i| {
        let (x, y) = (a[i], b[i]);
        match op {
            Op::Add => x.wrapping_add(y),
            Op::Sub => x.wrapping_sub(y),
            Op::AddSaturating if signed => (x as i8).saturating_add(y as i8) as u8,
            Op::AddSaturating => x.saturating_add(y),
            Op::SubSaturating if signed => (x as i8).saturating_sub(y as i8) as u8,
            Op::SubSaturating => x.saturating_sub(y),
            Op::And => x & y,
            Op::Or => x | y,
            Op::Xor => x ^ y,
            Op::Min if signed => (x as i8).min(y as i8) as u8,
            Op::Min => x.min(y),
            Op::Max if signed => (x as i8).max(y as i8) as u8,
            Op::Max => x.max(y),
        }
    })
}

/// [`compare16`], [`select16`], [`lanes16`], [`splat16`] and [`whole16`] in
/// one SSE2 register, x86-64's baseline; the select is SSE4.1's where the
/// build has it.
#[cfg(target_arch = "x86_64")]
mod sse2_bytes {
    use super::{Op, Order};
    use core::arch::x86_64::*;

    // One 16-byte load, never byte by byte: a register built from 16 byte
    // reads makes LLVM hold the array as 16 bytes, and its SLP pass packs
    // two of them carried round a loop into one 32-byte vector, taken apart
    // and put together at every turn (#4551). A `splat` is no `memset` for a
    // load to forward ([`splat16`]).
    #[inline]
    #[target_feature(enable = "sse2")]
    fn load(b: &[u8; 16]) -> __m128i {
        // SAFETY: the load reads the 16 bytes of `b`, unaligned.
        unsafe { _mm_loadu_si128(b.as_ptr().cast::<__m128i>()) }
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn stored(v: __m128i) -> [u8; 16] {
        let mut out = [0u8; 16];
        // SAFETY: the store writes the 16 bytes of `out`, unaligned.
        unsafe { _mm_storeu_si128(out.as_mut_ptr().cast::<__m128i>(), v) };
        out
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn splat(x: u8) -> [u8; 16] {
        stored(_mm_set1_epi8(x as i8))
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn whole(b: &[u8; 16]) -> [u8; 16] {
        stored(load(b))
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn compare(a: &[u8; 16], b: &[u8; 16], order: Order, signed: bool) -> [u8; 16] {
        let (x, y) = (load(a), load(b));
        let ones = _mm_set1_epi8(-1);
        // `x > y` and `x == y`; every other order is one of them, swapped or
        // negated. Unsigned, `x <= y` is `min(x, y) == x`.
        let r = if signed {
            match order {
                Order::Eq => _mm_cmpeq_epi8(x, y),
                Order::Ne => _mm_xor_si128(_mm_cmpeq_epi8(x, y), ones),
                Order::Gt => _mm_cmpgt_epi8(x, y),
                Order::Lt => _mm_cmpgt_epi8(y, x),
                Order::Le => _mm_xor_si128(_mm_cmpgt_epi8(x, y), ones),
                Order::Ge => _mm_xor_si128(_mm_cmpgt_epi8(y, x), ones),
            }
        } else {
            match order {
                Order::Eq => _mm_cmpeq_epi8(x, y),
                Order::Ne => _mm_xor_si128(_mm_cmpeq_epi8(x, y), ones),
                Order::Le => _mm_cmpeq_epi8(_mm_min_epu8(x, y), x),
                Order::Ge => _mm_cmpeq_epi8(_mm_max_epu8(x, y), x),
                Order::Gt => _mm_xor_si128(_mm_cmpeq_epi8(_mm_min_epu8(x, y), x), ones),
                Order::Lt => _mm_xor_si128(_mm_cmpeq_epi8(_mm_max_epu8(x, y), x), ones),
            }
        };
        stored(r)
    }

    // One `pblendvb` where the build has it. Written as three bitwise
    // operations, a select of `x` by its own sign became `pmaxsb`,
    // `pcmpgtb`, `pand` and `por` as soon as LLVM saw through the mask to
    // the compare: 3 instructions more a flip of fannkuch-redux (#4534).
    #[cfg(target_feature = "sse4.1")]
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub(super) fn select(mask: &[u8; 16], a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
        stored(_mm_blendv_epi8(load(b), load(a), load(mask)))
    }

    #[cfg(not(target_feature = "sse4.1"))]
    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn select(mask: &[u8; 16], a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
        let m = load(mask);
        stored(_mm_or_si128(
            _mm_and_si128(m, load(a)),
            _mm_andnot_si128(m, load(b)),
        ))
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    pub(super) fn lanes(a: &[u8; 16], b: &[u8; 16], op: Op, signed: bool) -> [u8; 16] {
        let (x, y) = (load(a), load(b));
        stored(match op {
            Op::Add => _mm_add_epi8(x, y),
            Op::Sub => _mm_sub_epi8(x, y),
            Op::AddSaturating if signed => _mm_adds_epi8(x, y),
            Op::AddSaturating => _mm_adds_epu8(x, y),
            Op::SubSaturating if signed => _mm_subs_epi8(x, y),
            Op::SubSaturating => _mm_subs_epu8(x, y),
            Op::And => _mm_and_si128(x, y),
            Op::Or => _mm_or_si128(x, y),
            Op::Xor => _mm_xor_si128(x, y),
            // SSE2 orders bytes only unsigned (`pminsb` is SSE4.1): with the
            // top bit flipped, `i8`'s order is `u8`'s.
            Op::Min | Op::Max if signed => {
                let top = _mm_set1_epi8(i8::MIN);
                let (ux, uy) = (_mm_xor_si128(x, top), _mm_xor_si128(y, top));
                let r = if op == Op::Min {
                    _mm_min_epu8(ux, uy)
                } else {
                    _mm_max_epu8(ux, uy)
                };
                _mm_xor_si128(r, top)
            }
            Op::Min => _mm_min_epu8(x, y),
            Op::Max => _mm_max_epu8(x, y),
        })
    }
}

/// [`compare16`], [`select16`], [`lanes16`], [`nibbles16`], [`splat16`] and
/// [`whole16`] in one NEON register.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod neon_bytes {
    use super::{Op, Order};
    use core::arch::aarch64::*;

    #[inline]
    #[target_feature(enable = "neon")]
    fn load(bytes: &[u8; 16]) -> uint8x16_t {
        // SAFETY: the load reads the 16 bytes of `bytes`, unaligned.
        unsafe { vld1q_u8(bytes.as_ptr()) }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    fn stored(v: uint8x16_t) -> [u8; 16] {
        let mut out = [0u8; 16];
        // SAFETY: the store writes the 16 bytes of `out`, unaligned.
        unsafe { vst1q_u8(out.as_mut_ptr(), v) };
        out
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn splat(x: u8) -> [u8; 16] {
        stored(vdupq_n_u8(x))
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn whole(b: &[u8; 16]) -> [u8; 16] {
        stored(load(b))
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn compare(a: &[u8; 16], b: &[u8; 16], order: Order, signed: bool) -> [u8; 16] {
        let (x, y) = (load(a), load(b));
        let r = if signed {
            let (x, y) = (vreinterpretq_s8_u8(x), vreinterpretq_s8_u8(y));
            match order {
                Order::Eq => vceqq_s8(x, y),
                Order::Ne => vmvnq_u8(vceqq_s8(x, y)),
                Order::Lt => vcltq_s8(x, y),
                Order::Le => vcleq_s8(x, y),
                Order::Gt => vcgtq_s8(x, y),
                Order::Ge => vcgeq_s8(x, y),
            }
        } else {
            match order {
                Order::Eq => vceqq_u8(x, y),
                Order::Ne => vmvnq_u8(vceqq_u8(x, y)),
                Order::Lt => vcltq_u8(x, y),
                Order::Le => vcleq_u8(x, y),
                Order::Gt => vcgtq_u8(x, y),
                Order::Ge => vcgeq_u8(x, y),
            }
        };
        stored(r)
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn select(mask: &[u8; 16], a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
        // `vbslq_u8` is an `and`/`orr` pair to LLVM, which reads one whose mask is a sign
        // compare as arithmetic on the lanes (`smax`, `and`, `orr`) instead of the one
        // `bsl`; written out, the instruction stays one.
        #[cfg(miri)]
        return stored(vbslq_u8(load(mask), load(a), load(b)));
        #[cfg(not(miri))]
        {
            let mut chosen = load(mask);
            // SAFETY: `bsl` reads and writes the three registers named alone.
            unsafe {
                core::arch::asm!(
                    "bsl {chosen:v}.16b, {a:v}.16b, {b:v}.16b",
                    chosen = inlateout(vreg) chosen,
                    a = in(vreg) load(a),
                    b = in(vreg) load(b),
                    options(pure, nomem, nostack, preserves_flags),
                );
            }
            stored(chosen)
        }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn lanes(a: &[u8; 16], b: &[u8; 16], op: Op, signed: bool) -> [u8; 16] {
        let (x, y) = (load(a), load(b));
        let (sx, sy) = (vreinterpretq_s8_u8(x), vreinterpretq_s8_u8(y));
        stored(match op {
            Op::Add => vaddq_u8(x, y),
            Op::Sub => vsubq_u8(x, y),
            Op::AddSaturating if signed => vreinterpretq_u8_s8(vqaddq_s8(sx, sy)),
            Op::AddSaturating => vqaddq_u8(x, y),
            Op::SubSaturating if signed => vreinterpretq_u8_s8(vqsubq_s8(sx, sy)),
            Op::SubSaturating => vqsubq_u8(x, y),
            Op::And => vandq_u8(x, y),
            Op::Or => vorrq_u8(x, y),
            Op::Xor => veorq_u8(x, y),
            Op::Min if signed => vreinterpretq_u8_s8(vminq_s8(sx, sy)),
            Op::Min => vminq_u8(x, y),
            Op::Max if signed => vreinterpretq_u8_s8(vmaxq_s8(sx, sy)),
            Op::Max => vmaxq_u8(x, y),
        })
    }

    #[inline]
    #[target_feature(enable = "neon")]
    pub(super) fn nibbles(mask: &[u8; 16]) -> u64 {
        // Each pair of bytes as one 16-bit lane, shifted right by 4 and
        // narrowed to its low byte: the low nibble of the first byte and the
        // high nibble of the second, so byte `i` lands in bits `4 i..4 i + 4`.
        let narrowed = vshrn_n_u16::<4>(vreinterpretq_u16_u8(load(mask)));
        vget_lane_u64::<0>(vreinterpret_u64_u8(narrowed))
    }
}

/// **Four bits a byte of `mask`**, each mask byte all ones or all zeros as a
/// compare writes it: bits `4 i..4 i + 4` set where byte `i` is. NEON's
/// `shrn` on aarch64, where no instruction gathers one bit a byte
/// (`high_bits` takes a loop there); byte by byte elsewhere. The first byte
/// that holds is the trailing zeros over 4.
#[inline(always)]
pub fn nibbles16(mask: &[u8; 16]) -> u64 {
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: the build enables NEON for every function (`cfg`).
    return unsafe { neon_bytes::nibbles(mask) };
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        let mut bits = 0u64;
        for (i, &b) in mask.iter().enumerate() {
            bits |= (u64::from(b >> 7) * 0xF) << (4 * i);
        }
        bits
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BLOCK, HALF, Tables, any_of, by_map, by_words, few_or_tables, high_bits, in_tables,
    };

    fn block(seed: &mut u64) -> [u8; BLOCK] {
        let mut out = [0u8; BLOCK];
        for b in out.iter_mut() {
            *seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *b = (*seed >> 56) as u8;
        }
        out
    }

    fn map_of(members: &[u8]) -> [u64; 4] {
        let mut map = [0u64; 4];
        for &b in members {
            map[usize::from(b >> 6)] |= 1 << (b & 63);
        }
        map
    }

    /// `high_bits` sets bit `i` exactly where byte `i` is at least 128, at
    /// each of its widths.
    #[test]
    fn high_bits_are_the_top_bits() {
        let mut seed = 5u64;
        for _ in 0..64 {
            let b = block(&mut seed);
            let top = |n: usize| (0..n).fold(0u64, |m, i| m | (u64::from(b[i] >> 7) << i));
            assert_eq!(high_bits::<64>(&b), top(64));
            assert_eq!(high_bits::<32>(b[..32].try_into().unwrap()), top(32));
            assert_eq!(high_bits::<16>(b[..16].try_into().unwrap()), top(16));
        }
    }

    /// Every way agrees with the byte-by-byte one, on sets of one row, of more
    /// than eight rows, of every byte and of none.
    #[test]
    fn every_way_agrees_with_the_map() {
        let mut seed = 3u64;
        let mut every = [0u8; 256];
        for (i, b) in every.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut wide = [0u8; 37];
        for (i, b) in wide.iter_mut().enumerate() {
            *b = (i * 7) as u8;
        }
        let sets: [&[u8]; 6] = [
            &[b';', b'\n', 0xFF, 0x80],
            &every,
            &wide,
            &[],
            &[0x00, 0x10, 0x20, 0x31],
            &[0x05; 4],
        ];
        let rounds = if cfg!(miri) { 4 } else { 200 };
        for members in sets {
            let tables = Tables::new(map_of(members));
            for _ in 0..rounds {
                let b = block(&mut seed);
                let want = by_map(&b, &tables);
                assert_eq!(in_tables(&b, &tables), want, "{members:?}");
                // Half a block finds what the block's first half does.
                let half = b.first_chunk::<HALF>().unwrap();
                assert_eq!(in_tables(half, &tables), want & 0xFFFF_FFFF, "{members:?}");
                assert_eq!(by_map(half, &tables), want & 0xFFFF_FFFF, "{members:?}");
                if (1..=3).contains(&members.len()) || members == [0x05; 4] {
                    let few = [
                        members[0],
                        members[members.len().min(2) - 1],
                        members[members.len() - 1],
                    ];
                    let want = by_map(&b, &Tables::new(map_of(&few)));
                    assert_eq!(any_of(&b, few), want);
                    assert_eq!(by_words(&b, few), want);
                    let one = [members[0]];
                    let two = [members[0], members[members.len() - 1]];
                    assert_eq!(any_of(&b, one), by_map(&b, &Tables::new(map_of(&one))));
                    assert_eq!(by_words(&b, one), any_of(&b, one));
                    assert_eq!(any_of(&b, two), by_map(&b, &Tables::new(map_of(&two))));
                    assert_eq!(by_words(&b, two), any_of(&b, two));
                    let three = [few[0], few[1], few[2]];
                    assert_eq!(few_or_tables(&b, three, 3, &tables), want);
                    let t1 = Tables::new(map_of(&one));
                    assert_eq!(few_or_tables(&b, three, 1, &t1), any_of(&b, one));
                    assert_eq!(
                        few_or_tables(&b, [two[0], two[1], 0], 2, &tables),
                        any_of(&b, two)
                    );
                }
                // With no member compared directly, the tables answer.
                let want = in_tables(&b, &tables);
                assert_eq!(few_or_tables(&b, [0; 3], 0, &tables), want, "{members:?}");
                let half = b.first_chunk::<HALF>().unwrap();
                assert_eq!(few_or_tables(half, [0; 3], 0, &tables), want & 0xFFFF_FFFF);
            }
        }
        for few in [[0u8, 0x80, 0xFF], *b";\n\n", [7, 7, 7]] {
            for _ in 0..rounds {
                let b = block(&mut seed);
                let half = b.first_chunk::<HALF>().unwrap();
                let want = by_map(&b, &Tables::new(map_of(&few))) & 0xFFFF_FFFF;
                assert_eq!(any_of(half, few), want);
                assert_eq!(by_words(half, few), want);
                assert_eq!(in_tables(half, &Tables::new(map_of(&few))), want);
            }
        }
        for few in [[0u8, 0x80, 0xFF], *b";\n\n", [7, 7, 7]] {
            for _ in 0..rounds {
                let b = block(&mut seed);
                let want = by_map(&b, &Tables::new(map_of(&few)));
                assert_eq!(any_of(&b, few), want);
                assert_eq!(by_words(&b, few), want);
            }
        }
    }
}
