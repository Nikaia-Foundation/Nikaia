//! The hash a map gets when nobody outside the program chose its keys.
//!
//! [ADR-010](../../../docs/specification/adr/adr-010.md) D5: provenance selects
//! a hash function and nothing else. Untrusted keys get the keyed, randomly
//! seeded hash that `std` gives every map by default; trusted keys get this one
//! - fast, fixed seed, not cryptographic and not trying to be.
//!
//! Two shapes of key reach it by two paths, and each has the function that was
//! measured best for it ([ADR-316](../../../docs/specification/adr/adr-316.md)
//! D5). A number, a `char`, a `bool` arrive through `write_u64` and its
//! siblings and are one Fx step each: the hash `rustc` used on its own tables
//! for years. Text arrives through `write`, at any length, and is first folded
//! into one word by the byte hash of `rustc-hash` 2 (`hash_bytes`, written in
//! Nikaia in `runtime/hash.nika`), which
//! reads a short key as two overlapping words instead of branching on its
//! length piece by piece. On 1BRC's names that halved the mispredictions a row
//! (3.42 to 1.62) and took 19 instructions off it; on `k-nucleotide`'s keys of
//! one length it cut 7 % of the instructions.
//!
//! It is here rather than behind a dependency for two reasons: it sits on the
//! hot path of every Nikaia program that aggregates anything, and a program
//! whose *hash function* comes from a crate it did not choose is a program
//! whose iteration order and worst case can change under it.
//!
//! What it is not: a defence against chosen keys. That is exactly why the
//! compiler picks between the two rather than making this the default, and why
//! a barrier in the provenance analysis widens to untrusted rather than to
//! here.

// `runtime/hash.nika` imports `std::hash`, so its names stand at the package root
// (#1601), not in a `hash` module of their own.
use crate::runtime::{fx_add, fx_finish, hash_bytes};
use std::hash::{BuildHasherDefault, Hasher};

/// **A map**: `std`'s own type over its own table, hashbrown's `RawTable`
/// written in Nikaia (`map.rs`, `runtime/table.nika`, #3754;
/// ADR-grammar-lowering-v1 D5), with the keyed hasher unless the type names another (#420).
/// `std`'s `HashMap` is the same table behind a wrapper whose `entry` reserves
/// a slot on every call, found or not; this one does not, and it compares and
/// hashes a text key a word at a time.
///
/// A map is made with `default()`: the type's default fills the hasher in
/// where the type is not written.
pub use crate::map::{Entry, HashMap};

/// A `HashMap` for keys the operator chose.
pub type TrustedMap<K, V> = HashMap<K, V, Fast>;

/// A `HashSet` for keys the operator chose.
pub type TrustedSet<K> = std::collections::HashSet<K, BuildHasherDefault<FxHasher>>;

/// **The fast hasher of a map position** (ADR-010 D9): what `TrustedMap` and
/// `TrustedSet` are written with, and the name Rust code gives a hidden type
/// parameter of a `pub` Nikaia item to vouch for its keys.
pub type Fast = BuildHasherDefault<FxHasher>;

/// **The keyed hasher of a map position** (D9): the randomly seeded one `std`
/// gives every map. It is the default of every hidden type parameter, so Rust
/// code that names a `pub` type holding maps gets the map that is safe for any
/// key.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub type Keyed = std::hash::RandomState;

/// **The keyed hasher on `wasm32-unknown`** (D9, ADR-010 D5, #276): Rust's
/// `RandomState` has no entropy source there and would hash with the same
/// keys in every instance, the HashDoS a keyed map exists to prevent. Its
/// keys come from `random_keys` once per instance, which reaches the host's
/// `crypto.getRandomValues` through `host-random`; SipHash keyed with them
/// is the hash.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[derive(Clone, Debug)]
pub struct Keyed {
    k0: u64,
    k1: u64,
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl Default for Keyed {
    fn default() -> Self {
        static KEYS: std::sync::OnceLock<(u64, u64)> = std::sync::OnceLock::new();
        let (k0, k1) = *KEYS.get_or_init(random_keys);
        Keyed { k0, k1 }
    }
}

// `SipHasher` is deprecated only in favour of `RandomState`, whose keys this
// target cannot draw; it is the one keyed SipHash stable Rust exposes.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(deprecated)]
impl std::hash::BuildHasher for Keyed {
    type Hasher = std::hash::SipHasher;

    fn build_hasher(&self) -> Self::Hasher {
        std::hash::SipHasher::new_with_keys(self.k0, self.k1)
    }
}

/// **Two random keys** (#276): a platform primitive (ADR-platform-layer-v1
/// D2), one `getrandom::fill` of sixteen bytes. On `wasm32-unknown` it is
/// the host's `env.nikaia_random` (`host-random`). A platform with no
/// random source stops the program: a keyed hash never falls back to a
/// fixed key (ADR-010 D5).
pub fn random_keys() -> (u64, u64) {
    let mut words = [[0u8; 8]; 2];
    getrandom::fill(words.as_flattened_mut()).expect("the platform has no source of random bytes");
    (u64::from_le_bytes(words[0]), u64::from_le_bytes(words[1]))
}

/// **What a hidden type parameter of a map position is bounded by** (D9): any
/// hasher a map can be made with. `Fast` and `Keyed` are the two the compiler
/// writes.
pub trait Seed: std::hash::BuildHasher + Default + Clone {}

impl<S: std::hash::BuildHasher + Default + Clone> Seed for S {}

/// A fast, non-cryptographic hash with a fixed seed: the shell Rust's
/// `Hasher` asks for, around the steps written in Nikaia
/// (`runtime/hash.nika`: `fx_add`, `fx_finish`, `hash_bytes`).
///
/// One multiply and one rotate per number written, and one more for text once
/// `hash_bytes` has made a word of it; no allocation, no state beyond the
/// accumulator. Every write folds into the same accumulator, so the order of
/// the parts of a compound key matters - which is what a hash of a tuple has to
/// promise.
#[derive(Default, Clone)]
pub struct FxHasher {
    hash: u64,
}

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.hash = fx_add(self.hash, word);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        self.add(hash_bytes(bytes));
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(n as u64);
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.add(n as u64);
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(n as u64);
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }

    /// The rotation that brings the multiply's top bits down to the ones a
    /// table picks its bucket from (`fx_finish`).
    #[inline]
    fn finish(&self) -> u64 {
        fx_finish(self.hash)
    }
}

/// **One CRC-32C step over a word** (ADR-371 D5): the CRC-32C of `word`'s
/// eight bytes, lowest first, continued from `crc`, without the inversions a
/// checksum adds before and after - the step SSE 4.2's `crc32` and ARMv8's
/// `crc32cx` take. One instruction where the build has SSE 4.2; a table
/// eight bytes at a time everywhere else, with the same value.
#[inline(always)]
pub fn crc32c(crc: u32, word: u64) -> u32 {
    #[cfg(all(target_arch = "x86_64", target_feature = "sse4.2"))]
    {
        crc32c::u64(crc, word)
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "sse4.2")))]
    {
        crc32c_by_table(crc, word)
    }
}

/// The reflected Castagnoli polynomial.
const CASTAGNOLI: u32 = 0x82F6_3B78;

/// `CRC32C_TABLES[k][b]`: the CRC of byte `b` followed by `k` zero bytes, so
/// that eight bytes are eight lookups (slicing by eight).
const CRC32C_TABLES: [[u32; 256]; 8] = {
    let mut tables = [[0u32; 256]; 8];
    let mut b = 0;
    while b < 256 {
        let mut crc = b as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ (CASTAGNOLI & (crc & 1).wrapping_neg());
            bit += 1;
        }
        tables[0][b] = crc;
        b += 1;
    }
    let mut k = 1;
    while k < 8 {
        let mut b = 0;
        while b < 256 {
            let before = tables[k - 1][b];
            tables[k][b] = (before >> 8) ^ tables[0][(before & 0xFF) as usize];
            b += 1;
        }
        k += 1;
    }
    tables
};

/// [`crc32c`] without the instruction.
#[cfg_attr(
    all(target_arch = "x86_64", target_feature = "sse4.2"),
    allow(dead_code)
)]
#[inline(always)]
fn crc32c_by_table(crc: u32, word: u64) -> u32 {
    let x = word ^ u64::from(crc);
    let t = &CRC32C_TABLES;
    let byte = |i: u32| ((x >> (8 * i)) & 0xFF) as usize;
    t[7][byte(0)]
        ^ t[6][byte(1)]
        ^ t[5][byte(2)]
        ^ t[4][byte(3)]
        ^ t[3][byte(4)]
        ^ t[2][byte(5)]
        ^ t[1][byte(6)]
        ^ t[0][byte(7)]
}

/// **The SHA-256 digest of `data`, its 32 bytes** (FIPS 180-4): the Nikaia
/// half's `sha256` (`runtime/hash.nika`, #2957), which takes the SHA
/// extensions where the build's CPU level has them.
pub fn sha256(data: &[u8]) -> crate::block::List<u8> {
    crate::runtime::sha256(data)
}

/// **The SHA-256 digest of `data` as 64 lowercase hex characters** (FIPS
/// 180-4), the same text `orchestrator::cache::sha256_hex` writes: the
/// bytes of [`sha256`], written in hex.
pub fn sha256_hex(data: &[u8]) -> crate::block::Text {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = crate::block::Text::with_capacity(64);
    for b in sha256(data) {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}

/// SHA-256's compression of `data[off..off + 64]` into `state` in hardware, a
/// platform primitive (ADR-platform-layer-v1) of a build whose CPU level has
/// `target::Instruction::Sha256` (ADR-371 D2, D6). Its caller asks
/// `target::has` in a `comptime`; in a build without the level it stops, as a
/// call the level does not offer.
#[inline]
pub fn sha256_block_hardware(state: &mut [u32], data: &[u8], off: i64) {
    let state: &mut [u32; 8] = state.try_into().expect("state holds eight words");
    let at = off as usize;
    let block: &[u8; 64] = data[at..at + 64].try_into().expect("a 64-byte block");
    #[cfg(all(
        target_arch = "x86_64",
        target_feature = "sha",
        target_feature = "ssse3",
        target_feature = "sse4.1"
    ))]
    sha256_ni::block(state, block);
    #[cfg(not(all(
        target_arch = "x86_64",
        target_feature = "sha",
        target_feature = "ssse3",
        target_feature = "sse4.1"
    )))]
    {
        let _ = (state, block);
        panic!("hash::sha256_block_hardware in a build whose CPU level has no SHA extensions");
    }
}

/// **The SHA-256 digest of `data` in Base85N** (the owner's encoding, spec
/// v0.5, the `base85n` crate as a platform primitive until its Nikaia port is
/// ready, over [`sha256`]: ADR-270 D19 as amended on #2941, ADR-platform-layer-v1): the key of
/// a `nikaia.proofs` entry, at most 40 characters for the 64 of hex. The
/// compiler reads it (`crates/nikaia-compiler/src/described.contracts`); no
/// program does, since `std.contracts` does not name it, and a program's
/// `std` is built without the feature `base85n`.
#[cfg(feature = "base85n")]
pub fn sha256_base85n(data: &[u8]) -> crate::block::Text {
    let digest = sha256(data);
    crate::block::Text::from(base85n::encode(&digest))
}

/// **A Base85N text's bytes in lowercase hex**, null where it does not
/// decode: the name of a side file of `nikaia.proofs`, which Base85N's
/// alphabet cannot give on every file system (ADR-270 D19 as amended).
#[cfg(feature = "base85n")]
pub fn base85n_hex(text: &str) -> Option<crate::block::Text> {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let bytes = base85n::decode(text).ok()?;
    let mut out = crate::block::Text::with_capacity(2 * bytes.len());
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    Some(out)
}
