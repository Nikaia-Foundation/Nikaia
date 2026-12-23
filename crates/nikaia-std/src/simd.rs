//! **Vectors a program holds** ([ADR-377](../../../docs/specification/adr/adr-377.md)):
//! `simd::Lanes[T]` at the build's width, `simd::Fixed[T, N]` at a width the
//! algorithm names, and `simd::Mask[T]` / `simd::Mask[T, N]`, what a
//! comparison answers.
//!
//! **The meaning is the same at every width, the lowering is the backend's**
//! (D6): a vector is an array of `N` lanes, and every operation is written
//! lane by lane over it, `#[inline(always)]`, which LLVM turns into the
//! vector instructions the CPU level offers: `pcmpeqq`, `pmuludq`, `pshufb`
//! for a constant shuffle, `pmaddubsw` / `pmaddwd` for `dot_pairs`. No
//! `unsafe` is written, here or in the program.
//!
//! **`Lanes[T]` holds as many lanes as the build's widest integer register**
//! (D1): 16 bytes at x86-64's baseline and on aarch64, 32 where the build
//! enables AVX2 (`--cpu=x86-64-v3`).
//!
//! **Float lanes keep the scalar's meaning** (D9): on `f32` and `f64` lanes
//! `+ - * /` and `sqrt` give each lane the bits the scalar operation gives,
//! and `sum()` adds neighbouring pairs in a fixed tree.

use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Not, Shl, Shr, Sub};

/// The bytes of the build's widest integer vector register (D1).
pub const WIDTH: usize = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
    32
} else {
    16
};

/// **A lane's type**: `u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `u64`, `i64`,
/// `f32`, `f64`. The bit operations work on the lane's bits, which is what a
/// mask of float lanes needs.
pub trait Lane:
    Copy + Default + PartialEq + PartialOrd + std::fmt::Debug + register_hint::Word + 'static
{
    /// Every bit set: a mask lane that holds.
    const ONES: Self;
    /// The bytes one lane takes.
    const SIZE: usize;
    /// `Lanes[Self]`: as many lanes as the build's widest register holds.
    type Lanes: Copy;
    /// `Mask[Self]`: what a comparison of two `Lanes[Self]` answers.
    type LanesMask: Copy;
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    fn not(self) -> Self;
    /// Whether any bit is set: a mask lane that holds.
    fn is_set(self) -> bool;
    /// The smaller of two lanes, as the scalar's `min`.
    fn least(self, other: Self) -> Self;
    /// The larger of two lanes, as the scalar's `max`.
    fn most(self, other: Self) -> Self;
    /// The lane read from `Self::SIZE` bytes, least significant first.
    fn from_le(bytes: &[u8]) -> Self;
    /// The lane written into `Self::SIZE` bytes, least significant first.
    fn to_le(self, out: &mut [u8]);
    /// The lane written into `Self::SIZE` bytes, most significant first.
    fn to_be(self, out: &mut [u8]);
    /// The lane's least significant byte.
    fn low_byte(self) -> u8;
    /// `Some(signed)` where the lane is one byte, `u8` or `i8`: a constant,
    /// so a choice by it is made while the program is built (`one_register`).
    const BYTE: Option<bool> = None;
    /// Sixteen one-byte lanes as bytes, copied whole (#4551); called only
    /// where `BYTE` is `Some`.
    #[inline(always)]
    fn bytes16(lanes: &[Self; 16]) -> [u8; 16] {
        std::array::from_fn(|i| lanes[i].low_byte())
    }
    /// The bytes back as the sixteen one-byte lanes they were, as
    /// `bytes16`.
    #[inline(always)]
    fn from_bytes16(bytes: [u8; 16]) -> [Self; 16] {
        std::array::from_fn(|i| Self::from_le(&bytes[i..i + 1]))
    }
}

/// **An integer lane**: the wrapping, saturating and shifting operations
/// (D3, D4), which float lanes do not offer (D9).
pub trait IntLane: Lane {
    fn wrapping_add(self, other: Self) -> Self;
    fn wrapping_sub(self, other: Self) -> Self;
    fn wrapping_mul(self, other: Self) -> Self;
    fn saturating_add(self, other: Self) -> Self;
    fn saturating_sub(self, other: Self) -> Self;
    fn shl(self, k: u32) -> Self;
    fn shr(self, k: u32) -> Self;
}

/// **A float lane** (D9): the scalar's IEEE operations, lane by lane.
pub trait FloatLane: Lane {
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul(self, other: Self) -> Self;
    fn div(self, other: Self) -> Self;
    fn sqrt(self) -> Self;
    fn abs(self) -> Self;
}

macro_rules! lane {
    ($t:ty, $size:expr $(; $($byte:tt)*)?) => {
        impl Lane for $t {
            $($($byte)*)?
            const ONES: Self = !0;
            const SIZE: usize = $size;
            type Lanes = Fixed<$t, { WIDTH / $size }>;
            type LanesMask = Mask<$t, { WIDTH / $size }>;
            #[inline(always)]
            fn and(self, other: Self) -> Self {
                self & other
            }
            #[inline(always)]
            fn or(self, other: Self) -> Self {
                self | other
            }
            #[inline(always)]
            fn xor(self, other: Self) -> Self {
                self ^ other
            }
            #[inline(always)]
            fn not(self) -> Self {
                !self
            }
            #[inline(always)]
            fn is_set(self) -> bool {
                self != 0
            }
            #[inline(always)]
            fn least(self, other: Self) -> Self {
                if other < self { other } else { self }
            }
            #[inline(always)]
            fn most(self, other: Self) -> Self {
                if other > self { other } else { self }
            }
            #[inline(always)]
            fn low_byte(self) -> u8 {
                self as u8
            }
            #[inline(always)]
            fn from_le(bytes: &[u8]) -> Self {
                let mut word = [0u8; $size];
                word.copy_from_slice(bytes);
                <$t>::from_le_bytes(word)
            }
            #[inline(always)]
            fn to_le(self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_le_bytes());
            }
            #[inline(always)]
            fn to_be(self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_be_bytes());
            }
        }
        impl IntLane for $t {
            #[inline(always)]
            fn wrapping_add(self, other: Self) -> Self {
                <$t>::wrapping_add(self, other)
            }
            #[inline(always)]
            fn wrapping_sub(self, other: Self) -> Self {
                <$t>::wrapping_sub(self, other)
            }
            #[inline(always)]
            fn wrapping_mul(self, other: Self) -> Self {
                <$t>::wrapping_mul(self, other)
            }
            #[inline(always)]
            fn saturating_add(self, other: Self) -> Self {
                <$t>::saturating_add(self, other)
            }
            #[inline(always)]
            fn saturating_sub(self, other: Self) -> Self {
                <$t>::saturating_sub(self, other)
            }
            #[inline(always)]
            fn shl(self, k: u32) -> Self {
                <$t>::wrapping_shl(self, k)
            }
            #[inline(always)]
            fn shr(self, k: u32) -> Self {
                <$t>::wrapping_shr(self, k)
            }
        }
    };
}

macro_rules! float_lane {
    ($t:ty, $bits:ty, $size:expr) => {
        impl Lane for $t {
            const ONES: Self = <$t>::from_bits(!0);
            const SIZE: usize = $size;
            type Lanes = Fixed<$t, { WIDTH / $size }>;
            type LanesMask = Mask<$t, { WIDTH / $size }>;
            #[inline(always)]
            fn and(self, other: Self) -> Self {
                <$t>::from_bits(self.to_bits() & other.to_bits())
            }
            #[inline(always)]
            fn or(self, other: Self) -> Self {
                <$t>::from_bits(self.to_bits() | other.to_bits())
            }
            #[inline(always)]
            fn xor(self, other: Self) -> Self {
                <$t>::from_bits(self.to_bits() ^ other.to_bits())
            }
            #[inline(always)]
            fn not(self) -> Self {
                <$t>::from_bits(!self.to_bits())
            }
            #[inline(always)]
            fn is_set(self) -> bool {
                self.to_bits() != 0
            }
            #[inline(always)]
            fn least(self, other: Self) -> Self {
                <$t>::min(self, other)
            }
            #[inline(always)]
            fn most(self, other: Self) -> Self {
                <$t>::max(self, other)
            }
            #[inline(always)]
            fn low_byte(self) -> u8 {
                self.to_bits() as u8
            }
            #[inline(always)]
            fn from_le(bytes: &[u8]) -> Self {
                let mut word = [0u8; $size];
                word.copy_from_slice(bytes);
                <$t>::from_bits(<$bits>::from_le_bytes(word))
            }
            #[inline(always)]
            fn to_le(self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_bits().to_le_bytes());
            }
            #[inline(always)]
            fn to_be(self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_bits().to_be_bytes());
            }
        }
        impl FloatLane for $t {
            #[inline(always)]
            fn add(self, other: Self) -> Self {
                self + other
            }
            #[inline(always)]
            fn sub(self, other: Self) -> Self {
                self - other
            }
            #[inline(always)]
            fn mul(self, other: Self) -> Self {
                self * other
            }
            #[inline(always)]
            fn div(self, other: Self) -> Self {
                self / other
            }
            #[inline(always)]
            fn sqrt(self) -> Self {
                <$t>::sqrt(self)
            }
            #[inline(always)]
            fn abs(self) -> Self {
                <$t>::abs(self)
            }
        }
    };
}

lane!(u8, 1;
    const BYTE: Option<bool> = Some(false);
    #[inline(always)]
    fn bytes16(lanes: &[u8; 16]) -> [u8; 16] {
        byte_blocks::whole16(lanes)
    }
    #[inline(always)]
    fn from_bytes16(bytes: [u8; 16]) -> [u8; 16] {
        bytes
    }
);
lane!(i8, 1;
    const BYTE: Option<bool> = Some(true);
    #[inline(always)]
    fn bytes16(lanes: &[i8; 16]) -> [u8; 16] {
        byte_blocks::unsigned16(lanes)
    }
    #[inline(always)]
    fn from_bytes16(bytes: [u8; 16]) -> [i8; 16] {
        byte_blocks::signed16(bytes)
    }
);
lane!(u16, 2);
lane!(i16, 2);
lane!(u32, 4);
lane!(i32, 4);
lane!(u64, 8);
lane!(i64, 8);
float_lane!(f32, u32, 4);
float_lane!(f64, u64, 8);

/// **`simd::Lanes[T]`**: `T`'s lanes at the build's width (D1).
pub type Lanes<T> = <T as Lane>::Lanes;
/// **`simd::Mask[T]`**: what a comparison of two `Lanes[T]` answers (D5).
pub type LanesMask<T> = <T as Lane>::LanesMask;

/// **`simd::Fixed[T, N]`**: `N` lanes of `T` on every target (D2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fixed<T: Lane, const N: usize>([T; N]);

/// **Its lanes are computed by here** (ADR-hint-here-v1 D2), in one vector
/// register; wider than the target's, it does not compile.
impl<T: Lane, const N: usize> crate::hint::OneRegister for Fixed<T, N> {
    #[inline(always)]
    fn here(self) {
        register_hint::vector(self.0);
    }
}

/// **`simd::Mask[T, N]`**: one answer a lane, read as positions (D5). A lane
/// that holds is all ones, one that does not all zeros, as the compare
/// instructions write them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mask<T: Lane, const N: usize>([T; N]);

/// **A vector a load or a `splat` makes**: the type the program wrote down.
pub trait Vector: Copy {
    /// The lane's type.
    type Item: Lane;
    /// Every lane `x`.
    fn splat(x: Self::Item) -> Self;
    /// The lanes read from `bytes`, which hold exactly as many as fit.
    fn from_bytes(bytes: &[u8]) -> Self;
    /// The lanes written into `bytes`, which hold exactly as many as fit,
    /// each least significant byte first.
    fn to_bytes(self, bytes: &mut [u8]);
    /// The lanes written into `bytes`, each most significant byte first.
    fn to_bytes_be(self, bytes: &mut [u8]);
    /// The bytes it reads.
    const BYTES: usize;
}

impl<T: Lane, const N: usize> Vector for Fixed<T, N> {
    type Item = T;
    const BYTES: usize = N * T::SIZE;
    #[inline(always)]
    fn splat(x: T) -> Self {
        // Sixteen byte lanes made in one register: `[x; N]` is a `memset`,
        // which a 16-byte load of it takes as a multiply and a broadcast of
        // 8 bytes (`byte_blocks::splat16`).
        if const { one_register::<T, N>().is_some() } {
            return Fixed(lanes_of(byte_blocks::splat16(x.low_byte())));
        }
        Fixed([x; N])
    }
    #[inline(always)]
    fn from_bytes(bytes: &[u8]) -> Self {
        // Sixteen bytes read whole, as one register holds them (#4551).
        if const { one_register::<T, N>().is_some() } {
            let sixteen: &[u8; 16] = bytes.try_into().expect("16 bytes");
            return Fixed(lanes_of(byte_blocks::whole16(sixteen)));
        }
        Fixed(std::array::from_fn(|i| {
            T::from_le(&bytes[i * T::SIZE..(i + 1) * T::SIZE])
        }))
    }
    #[inline(always)]
    fn to_bytes(self, bytes: &mut [u8]) {
        for (lane, out) in self.0.iter().zip(bytes.chunks_exact_mut(T::SIZE)) {
            lane.to_le(out);
        }
    }
    #[inline(always)]
    fn to_bytes_be(self, bytes: &mut [u8]) {
        for (lane, out) in self.0.iter().zip(bytes.chunks_exact_mut(T::SIZE)) {
            lane.to_be(out);
        }
    }
}

/// **`simd::load(b, at)`**: the lanes in `b[at..<at + count * size]`, least
/// significant byte first. It reads what that cut reads and stops the
/// program where that cut would (D3).
#[inline(always)]
#[track_caller]
pub fn load<V: Vector>(bytes: &[u8], at: i64) -> V {
    let cut = crate::index::get(
        bytes,
        crate::index::at(at..at.wrapping_add(V::BYTES as i64)),
    );
    V::from_bytes(cut)
}

/// **A load the bounds walk proved inside** (ADR-prover-checks-v2 D4): the bytes it
/// reads, handed over by `proven::array`.
#[inline(always)]
pub fn load_proven<V: Vector, const B: usize>(bytes: &[u8; B]) -> V {
    V::from_bytes(bytes)
}

/// **`simd::store(b, at, v)`** (D14): `v`'s lanes written into
/// `b[at..<at + count * size]`, least significant byte first. It writes what
/// that cut holds and stops the program where that cut would.
#[inline(always)]
#[track_caller]
pub fn store<V: Vector>(bytes: &mut [u8], at: i64, v: V) {
    let cut = &mut bytes[crate::index::at(at..at.wrapping_add(V::BYTES as i64))];
    v.to_bytes(cut);
}

/// **`simd::store_be(b, at, v)`** (D14): as [`store`], each lane most
/// significant byte first.
#[inline(always)]
#[track_caller]
pub fn store_be<V: Vector>(bytes: &mut [u8], at: i64, v: V) {
    let cut = &mut bytes[crate::index::at(at..at.wrapping_add(V::BYTES as i64))];
    v.to_bytes_be(cut);
}

/// **A store the bounds walk proved inside** (ADR-prover-checks-v2 D4): the
/// bytes it writes, handed over by `proven::array_mut`.
#[inline(always)]
pub fn store_proven<V: Vector, const B: usize>(bytes: &mut [u8; B], v: V) {
    v.to_bytes(bytes);
}

/// **A `store_be` the bounds walk proved inside**.
#[inline(always)]
pub fn store_be_proven<V: Vector, const B: usize>(bytes: &mut [u8; B], v: V) {
    v.to_bytes_be(bytes);
}

/// **`simd::splat(x)`**: every lane `x`.
#[inline(always)]
pub fn splat<V: Vector>(x: V::Item) -> V {
    V::splat(x)
}

/// **`simd::select(mask, a, b)`**: `a`'s lane where the mask holds, `b`'s
/// where it does not.
#[inline(always)]
#[allow(clippy::needless_range_loop)] // `from_fn` left a call a select (#4302)
pub fn select<T: Lane, const N: usize>(
    mask: Mask<T, N>,
    a: Fixed<T, N>,
    b: Fixed<T, N>,
) -> Fixed<T, N> {
    if const { one_register::<T, N>().is_some() } {
        return Fixed(lanes_of(byte_blocks::select16(
            &bytes_of(&mask.0),
            &bytes_of(&a.0),
            &bytes_of(&b.0),
        )));
    }
    // A loop, not `array::from_fn`: LLVM left that a call a select (#4302).
    let mut out = b.0;
    for i in 0..N {
        out[i] = a.0[i].and(mask.0[i]).or(b.0[i].and(mask.0[i].not()));
    }
    Fixed(out)
}

/// **Sixteen lanes of one byte**, `u8` or `i8`: `Some(signed)` where a
/// compare or a select of them is one instruction on a register of 16 bytes
/// (`byte_blocks::compare16`), which keeps a vector a loop carries whole;
/// LLVM splits one whose lanes it reads from an array into parts and puts it
/// back together at every turn (#4302). A constant, asked in a `const`
/// block: the branch not taken is not in the code LLVM sees at all. Where
/// it was, a lane-by-lane path LLVM had not yet removed when it split the
/// arrays made it hold each vector as 16 bytes apart (#4551).
const fn one_register<T: Lane, const N: usize>() -> Option<bool> {
    // SSE2 on x86-64, NEON on aarch64; elsewhere LLVM's own code.
    if N == 16
        && cfg!(any(
            target_arch = "x86_64",
            all(target_arch = "aarch64", target_feature = "neon")
        ))
    {
        T::BYTE
    } else {
        None
    }
}

/// The 16 one-byte lanes of a vector `one_register` admits, as bytes,
/// copied whole: a copy lane by lane leaves LLVM holding the vector as 16
/// bytes apart, which its SLP pass packs anew, a pair of them a loop carries
/// into one 32-byte vector taken apart at every turn (#4551).
#[inline(always)]
fn bytes_of<T: Lane, const N: usize>(lanes: &[T; N]) -> [u8; 16] {
    let sixteen: &[T; 16] = (&lanes[..]).try_into().expect("16 lanes");
    T::bytes16(sixteen)
}

/// The bytes back as the 16 lanes they were, copied whole as `bytes_of`
/// copies them.
#[inline(always)]
fn lanes_of<T: Lane, const N: usize>(bytes: [u8; 16]) -> [T; N] {
    let sixteen = T::from_bytes16(bytes);
    (&sixteen[..]).try_into().expect("16 lanes")
}

/// The lanes of a compare `byte_blocks::compare16` made, whose bytes are
/// 0 or 255: each lane tested, not read back with `from_le`. LLVM sees
/// through this one to the compare's own mask; through `from_le` the hash
/// table's probe cost 3 more instructions a row of the brc benchmark.
#[inline(always)]
fn mask_of<T: Lane, const N: usize>(bytes: [u8; 16]) -> [T; N] {
    std::array::from_fn(|i| if bytes[i] != 0 { T::ONES } else { T::default() })
}

/// Each lane of `a` with the lane of `b` beside it by `op`, in one
/// register (`byte_blocks::lanes16`) where `one_register` admits the vector:
/// LLVM sorts the lanes of one it reads from an array into groups it
/// computes apart and blends back together at every turn (#4418).
#[inline(always)]
fn by_register<T: Lane, const N: usize>(
    a: &[T; N],
    b: &[T; N],
    op: byte_blocks::Op,
    signed: bool,
) -> [T; N] {
    lanes_of(byte_blocks::lanes16(&bytes_of(a), &bytes_of(b), op, signed))
}

macro_rules! lanewise {
    ($($name:ident $(= $op:ident)?),*) => {
        $(
            #[inline(always)]
            pub fn $name(self, other: Self) -> Self {
                $(
                    if let Some(signed) = const { one_register::<T, N>() } {
                        return Fixed(by_register(&self.0, &other.0, byte_blocks::Op::$op, signed));
                    }
                )?
                Fixed(std::array::from_fn(|i| self.0[i].$name(other.0[i])))
            }
        )*
    };
}

macro_rules! compare {
    ($($name:ident $op:tt $order:ident),*) => {
        $(
            #[inline(always)]
            pub fn $name(self, other: Self) -> Mask<T, N> {
                if let Some(signed) = const { one_register::<T, N>() } {
                    return Mask(mask_of(byte_blocks::compare16(
                        &bytes_of(&self.0),
                        &bytes_of(&other.0),
                        byte_blocks::Order::$order,
                        signed,
                    )));
                }
                Mask(std::array::from_fn(|i| if self.0[i] $op other.0[i] { T::ONES } else { T::default() }))
            }
        )*
    };
}

impl<T: Lane, const N: usize> Fixed<T, N> {
    /// **`Fixed.from([…])`**: the lanes in the order written.
    #[inline(always)]
    pub const fn from(lanes: [T; N]) -> Self {
        Fixed(lanes)
    }

    compare!(eq == Eq, ne != Ne, lt < Lt, le <= Le, gt > Gt, ge >= Ge);

    /// The smaller of each pair of lanes, in one register where
    /// `one_register` admits the vector (#4463).
    #[inline(always)]
    pub fn min(self, other: Self) -> Self {
        if let Some(signed) = const { one_register::<T, N>() } {
            let lanes = by_register(&self.0, &other.0, byte_blocks::Op::Min, signed);
            return Fixed(lanes);
        }
        Fixed(std::array::from_fn(|i| self.0[i].least(other.0[i])))
    }

    /// The larger of each pair of lanes, in one register as `min`.
    #[inline(always)]
    pub fn max(self, other: Self) -> Self {
        if let Some(signed) = const { one_register::<T, N>() } {
            let lanes = by_register(&self.0, &other.0, byte_blocks::Op::Max, signed);
            return Fixed(lanes);
        }
        Fixed(std::array::from_fn(|i| self.0[i].most(other.0[i])))
    }

    /// **`lane(i)`**, checked as an index is.
    #[inline(always)]
    #[track_caller]
    pub fn lane(self, i: i64) -> T {
        let at = crate::index::at(i);
        // Read from a copy made whole in one register, so the vector stays
        // whole: LLVM splits an array one lane is read from into that lane
        // and the rest, and its SLP pass then packs a pair of such vectors a
        // loop carries into one 32-byte vector, taken apart and put together
        // at every turn (`byte_blocks::whole16`, #4551).
        if const { one_register::<T, N>().is_some() } {
            let bytes = byte_blocks::whole16(&bytes_of(&self.0));
            return T::from_le(std::slice::from_ref(crate::index::get(&bytes[..], at)));
        }
        *crate::index::get(&self.0[..], at)
    }

    /// The smallest lane.
    #[inline(always)]
    pub fn min_lane(self) -> T {
        self.0.iter().fold(self.0[0], |m, &x| m.least(x))
    }

    /// The largest lane.
    #[inline(always)]
    pub fn max_lane(self) -> T {
        self.0.iter().fold(self.0[0], |m, &x| m.most(x))
    }

    /// The lanes in the order `of` names them. The checker has proved each
    /// index constant and below `N` (`NK1298`), so the mask only keeps the
    /// lowering free of a check.
    #[inline(always)]
    pub fn shuffle(self, of: Fixed<u8, N>) -> Self {
        Fixed(std::array::from_fn(|i| self.0[of.0[i] as usize & (N - 1)]))
    }

    /// The lanes of `self` and `other` written one after the other, in the
    /// order `of` names them: below `N` a lane of `self`, from `N` on lane
    /// `of[i] - N` of `other` (ADR-377 D12). The checker has proved each index
    /// constant and below `2N` (`NK1298`), so the mask only keeps the lowering
    /// free of a check; the backend matches the pattern (D6).
    #[inline(always)]
    pub fn shuffle_with(self, other: Self, of: Fixed<u8, N>) -> Self {
        Fixed(std::array::from_fn(|i| {
            let k = of.0[i] as usize & (2 * N - 1);
            if k < N { self.0[k] } else { other.0[k - N] }
        }))
    }

    /// The number of lanes.
    #[inline(always)]
    pub fn count(self) -> i64 {
        N as i64
    }
}

/// **A lookup by indices known at run time** (D10): a platform primitive
/// (ADR-platform-layer-v1), `byte_blocks::lookup`'s `pshufb` at 16, 32 and 64
/// lanes, byte by byte below 16.
impl<const N: usize> Fixed<u8, N> {
    /// The bytes of this table that `idx` names: lane `i` is
    /// `self.lane(idx.lane(i))`. The checker has proved each index below `N`
    /// (`NK1298`), so no lane is checked here.
    #[inline(always)]
    pub fn lookup(self, idx: Fixed<u8, N>) -> Self {
        self.looked_up(idx, false)
    }

    /// As [`Self::lookup`], with a lane whose index is `N` or more 0.
    #[inline(always)]
    pub fn lookup_or_zero(self, idx: Fixed<u8, N>) -> Self {
        self.looked_up(idx, true)
    }

    #[inline(always)]
    fn looked_up(self, idx: Fixed<u8, N>, zero: bool) -> Self {
        let table = |i: usize| self.0[i];
        let index = |i: usize| idx.0[i];
        // Copied whole, not lane by lane (`bytes_of`, #4551), and chosen
        // in a `const` block (`one_register`).
        if const { N == 16 } {
            let out = byte_blocks::lookup::<16>(&bytes_of(&self.0), &bytes_of(&idx.0), zero);
            return Fixed(lanes_of(out));
        }
        match N {
            32 => {
                let out = byte_blocks::lookup::<32>(
                    &std::array::from_fn(table),
                    &std::array::from_fn(index),
                    zero,
                );
                return Fixed(std::array::from_fn(|i| out[i]));
            }
            64 => {
                let out = byte_blocks::lookup::<64>(
                    &std::array::from_fn(table),
                    &std::array::from_fn(index),
                    zero,
                );
                return Fixed(std::array::from_fn(|i| out[i]));
            }
            _ => {}
        }
        Fixed(std::array::from_fn(|i| {
            let at = usize::from(idx.0[i]);
            if at < N { self.0[at] } else { 0 }
        }))
    }
}

impl<T: IntLane, const N: usize> Fixed<T, N> {
    // `wrapping_mul` stays lane by lane: SSE2 has no byte multiply.
    lanewise!(
        wrapping_add = Add,
        wrapping_sub = Sub,
        wrapping_mul,
        saturating_add = AddSaturating,
        saturating_sub = SubSaturating
    );

    /// The lanes added, wrapping.
    #[inline(always)]
    pub fn wrapping_sum(self) -> T {
        self.0
            .iter()
            .fold(T::default(), |sum, &x| sum.wrapping_add(x))
    }
}

impl<T: FloatLane, const N: usize> Fixed<T, N> {
    /// Each lane's square root, as the scalar's `sqrt`.
    #[inline(always)]
    pub fn sqrt(self) -> Self {
        Fixed(std::array::from_fn(|i| self.0[i].sqrt()))
    }

    /// Each lane's absolute value.
    #[inline(always)]
    pub fn abs(self) -> Self {
        Fixed(std::array::from_fn(|i| self.0[i].abs()))
    }

    /// **The lanes added in a fixed tree** (D9): neighbouring pairs, then the
    /// pairs' sums, to one lane; the same order on every target.
    #[inline(always)]
    pub fn sum(self) -> T {
        let mut lanes = self.0;
        let mut n = N;
        while n > 1 {
            n /= 2;
            for i in 0..n {
                lanes[i] = lanes[2 * i].add(lanes[2 * i + 1]);
            }
        }
        lanes[0]
    }
}

macro_rules! float_ops {
    ($($trait:ident $name:ident),*) => {
        $(
            impl<T: FloatLane, const N: usize> $trait for Fixed<T, N> {
                type Output = Self;
                #[inline(always)]
                fn $name(self, other: Self) -> Self {
                    // Four `f64` lanes as one AVX register where the build
                    // has AVX (`float_lanes`, ADR-371 D2): the instruction
                    // rounds each lane as the scalar does (D9), and a
                    // whole-register access keeps LLVM from splitting the
                    // lanes into scalars it repacks on every use (#3857).
                    // The type test is decided when compiling.
                    #[cfg(all(target_arch = "x86_64", target_feature = "avx"))]
                    {
                        use std::any::Any;
                        let a = (&self.0 as &dyn Any).downcast_ref::<[f64; 4]>();
                        let b = (&other.0 as &dyn Any).downcast_ref::<[f64; 4]>();
                        if let (Some(a), Some(b)) = (a, b) {
                            let lanes = float_lanes::$name(*a, *b);
                            if let Some(lanes) = (&lanes as &dyn Any).downcast_ref::<[T; N]>() {
                                return Fixed(*lanes);
                            }
                        }
                        // Eight lanes as two such registers (mandelbrot's
                        // `Fixed[f64, 8]`): the same splitting otherwise.
                        let a = (&self.0 as &dyn Any).downcast_ref::<[f64; 8]>();
                        let b = (&other.0 as &dyn Any).downcast_ref::<[f64; 8]>();
                        if let (Some(a), Some(b)) = (a, b) {
                            let [a0, a1, a2, a3, a4, a5, a6, a7] = *a;
                            let [b0, b1, b2, b3, b4, b5, b6, b7] = *b;
                            let [l0, l1, l2, l3] = float_lanes::$name([a0, a1, a2, a3], [b0, b1, b2, b3]);
                            let [h0, h1, h2, h3] = float_lanes::$name([a4, a5, a6, a7], [b4, b5, b6, b7]);
                            let lanes = [l0, l1, l2, l3, h0, h1, h2, h3];
                            if let Some(lanes) = (&lanes as &dyn Any).downcast_ref::<[T; N]>() {
                                return Fixed(*lanes);
                            }
                        }
                    }
                    Fixed(std::array::from_fn(|i| FloatLane::$name(self.0[i], other.0[i])))
                }
            }
        )*
    };
}
float_ops!(Add add, Sub sub, Mul mul, Div div);

macro_rules! shifts {
    ($($k:ty),*) => {
        $(
            impl<T: IntLane, const N: usize> Shl<$k> for Fixed<T, N> {
                type Output = Self;
                #[inline(always)]
                fn shl(self, k: $k) -> Self {
                    Fixed(std::array::from_fn(|i| self.0[i].shl(k as u32)))
                }
            }
            impl<T: IntLane, const N: usize> Shr<$k> for Fixed<T, N> {
                type Output = Self;
                #[inline(always)]
                fn shr(self, k: $k) -> Self {
                    Fixed(std::array::from_fn(|i| self.0[i].shr(k as u32)))
                }
            }
        )*
    };
}
shifts!(u32);

macro_rules! bits {
    ($ty:ident) => {
        impl<T: Lane, const N: usize> BitAnd for $ty<T, N> {
            type Output = Self;
            #[inline(always)]
            fn bitand(self, other: Self) -> Self {
                if let Some(signed) = const { one_register::<T, N>() } {
                    let lanes = by_register(&self.0, &other.0, byte_blocks::Op::And, signed);
                    return $ty(lanes);
                }
                $ty(std::array::from_fn(|i| self.0[i].and(other.0[i])))
            }
        }
        impl<T: Lane, const N: usize> BitOr for $ty<T, N> {
            type Output = Self;
            #[inline(always)]
            fn bitor(self, other: Self) -> Self {
                if let Some(signed) = const { one_register::<T, N>() } {
                    let lanes = by_register(&self.0, &other.0, byte_blocks::Op::Or, signed);
                    return $ty(lanes);
                }
                $ty(std::array::from_fn(|i| self.0[i].or(other.0[i])))
            }
        }
        impl<T: Lane, const N: usize> BitXor for $ty<T, N> {
            type Output = Self;
            #[inline(always)]
            fn bitxor(self, other: Self) -> Self {
                if let Some(signed) = const { one_register::<T, N>() } {
                    let lanes = by_register(&self.0, &other.0, byte_blocks::Op::Xor, signed);
                    return $ty(lanes);
                }
                $ty(std::array::from_fn(|i| self.0[i].xor(other.0[i])))
            }
        }
        impl<T: Lane, const N: usize> Not for $ty<T, N> {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self {
                if let Some(signed) = const { one_register::<T, N>() } {
                    let lanes = by_register(&self.0, &[T::ONES; N], byte_blocks::Op::Xor, signed);
                    return $ty(lanes);
                }
                $ty(std::array::from_fn(|i| self.0[i].not()))
            }
        }
    };
}
bits!(Fixed);
bits!(Mask);

impl<T: Lane, const N: usize> Mask<T, N> {
    /// Whether lane `i` holds.
    #[inline(always)]
    fn holds(&self, i: usize) -> bool {
        self.0[i].is_set()
    }

    /// Four bits a lane, where a mask of 16 byte lanes is cheaper read so
    /// than one bit a lane: aarch64, which has no `pmovmskb` (#4302).
    #[inline(always)]
    fn nibbles(&self) -> Option<u64> {
        if const {
            cfg!(all(target_arch = "aarch64", target_feature = "neon"))
                && T::BYTE.is_some()
                && N == 16
        } {
            Some(byte_blocks::nibbles16(&bytes_of(&self.0)))
        } else {
            None
        }
    }

    /// The first lane that holds, or nothing.
    #[inline(always)]
    pub fn first(self) -> Option<i64> {
        if let Some(n) = self.nibbles() {
            return if n == 0 {
                None
            } else {
                Some(i64::from(n.trailing_zeros() / 4))
            };
        }
        let bits = self.bits();
        if bits == 0 {
            None
        } else {
            Some(i64::from(bits.trailing_zeros()))
        }
    }

    /// The last lane that holds, or nothing (ADR-377 D15): one count of
    /// the leading zeros over the mask's bits, the counterpart of `first`.
    #[inline(always)]
    pub fn last(self) -> Option<i64> {
        if let Some(n) = self.nibbles() {
            return if n == 0 {
                None
            } else {
                Some(15 - i64::from(n.leading_zeros() / 4))
            };
        }
        let bits = self.bits();
        if bits == 0 {
            None
        } else {
            Some(63 - i64::from(bits.leading_zeros()))
        }
    }

    /// Lane `i` as bit `i`; `N` is at most 64 (ADR-377 D2).
    #[inline(always)]
    fn bits(&self) -> u64 {
        // A byte lane that holds is all ones: one `pmovmskb` a 16 or 32
        // lanes, where LLVM would gather the bits one by one.
        if const { T::SIZE == 1 && N == 16 } {
            return byte_blocks::high_bits::<16>(&bytes_of(&self.0));
        }
        if const { T::SIZE == 1 } {
            let byte = |i: usize| self.0[i].low_byte();
            match N {
                32 => return byte_blocks::high_bits::<32>(&std::array::from_fn(byte)),
                64 => return byte_blocks::high_bits::<64>(&std::array::from_fn(byte)),
                _ => {}
            }
        }
        let mut bits = 0u64;
        for i in 0..N {
            bits |= u64::from(self.holds(i)) << i;
        }
        bits
    }

    /// The lanes that hold, rising: the set bits of `bits`, one step each,
    /// where a walk over the lanes would test every one of them.
    #[inline(always)]
    pub fn positions(self) -> impl Iterator<Item = i64> {
        if let Some(n) = self.nibbles() {
            return SetBits(n & ONE_A_NIBBLE, 2);
        }
        SetBits(self.bits(), 0)
    }

    /// How many lanes hold.
    #[inline(always)]
    pub fn count(self) -> i64 {
        if let Some(n) = self.nibbles() {
            return i64::from((n & ONE_A_NIBBLE).count_ones());
        }
        i64::from(self.bits().count_ones())
    }

    /// Whether any lane holds.
    #[inline(always)]
    pub fn any(self) -> bool {
        if let Some(n) = self.nibbles() {
            return n != 0;
        }
        self.bits() != 0
    }

    /// Whether every lane holds.
    #[inline(always)]
    pub fn all(self) -> bool {
        let every = if N == 64 { u64::MAX } else { (1u64 << N) - 1 };
        self.bits() == every
    }
}

/// The low bit of each nibble: one bit a lane of a mask read four bits a
/// lane (`nibbles`).
const ONE_A_NIBBLE: u64 = 0x1111_1111_1111_1111;

/// The set bits of a mask's `bits`, lowest first, each bit's place shifted
/// right by the second field: 0 for one bit a lane, 2 for four.
struct SetBits(u64, u32);

impl Iterator for SetBits {
    type Item = i64;

    #[inline(always)]
    fn next(&mut self) -> Option<i64> {
        if self.0 == 0 {
            return None;
        }
        let at = self.0.trailing_zeros() >> self.1;
        self.0 &= self.0 - 1;
        Some(i64::from(at))
    }
}

/// **`dot_pairs`, `widen` and `narrow_saturating` change the lane's width**
/// (D3), so each is written for every count a `Fixed` may have.
macro_rules! widths {
    (@pair $n:literal, $($narrow:ident $wide:ident),*) => {
        $(
            impl Fixed<$narrow, $n> {
                /// Each lane in a lane of twice the width.
                #[inline(always)]
                pub fn widen(self) -> Fixed<$wide, $n> {
                    Fixed(std::array::from_fn(|i| <$wide>::from(self.0[i])))
                }
            }
            impl Fixed<$wide, $n> {
                /// Each lane in a lane of half the width, the nearest value
                /// it holds where it does not fit.
                #[inline(always)]
                pub fn narrow_saturating(self) -> Fixed<$narrow, $n> {
                    Fixed(std::array::from_fn(|i| {
                        self.0[i].clamp(<$wide>::from(<$narrow>::MIN), <$wide>::from(<$narrow>::MAX)) as $narrow
                    }))
                }
            }
        )*
    };
    ($($n:literal / $half:literal),*) => {
        $(
            impl Fixed<u8, $n> {
                /// Each lane times `w`'s, each neighbouring pair added into
                /// an `i16`, saturating (`pmaddubsw`).
                #[inline(always)]
                pub fn dot_pairs(self, w: Fixed<i8, $n>) -> Fixed<i16, $half> {
                    Fixed(std::array::from_fn(|i| {
                        let a = i32::from(self.0[2 * i]) * i32::from(w.0[2 * i]);
                        let b = i32::from(self.0[2 * i + 1]) * i32::from(w.0[2 * i + 1]);
                        (a + b).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
                    }))
                }
            }
            impl Fixed<i16, $n> {
                /// Each lane times `w`'s, each neighbouring pair added into
                /// an `i32`, wrapping (`pmaddwd`).
                #[inline(always)]
                pub fn dot_pairs(self, w: Fixed<i16, $n>) -> Fixed<i32, $half> {
                    Fixed(std::array::from_fn(|i| {
                        let a = i32::from(self.0[2 * i]) * i32::from(w.0[2 * i]);
                        let b = i32::from(self.0[2 * i + 1]) * i32::from(w.0[2 * i + 1]);
                        a.wrapping_add(b)
                    }))
                }
            }
            widths!(@pair $n, u8 u16, i8 i16, u16 u32, i16 i32, u32 u64, i32 i64);
        )*
    };
}
widths!(2 / 1, 4 / 2, 8 / 4, 16 / 8, 32 / 16, 64 / 32);
