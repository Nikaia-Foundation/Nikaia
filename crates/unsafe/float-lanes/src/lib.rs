//! **Four `f64` lanes as one AVX register**: `add`, `sub`, `mul` and `div`
//! of `[f64; 4]` as one `vaddpd`, `vsubpd`, `vmulpd` or `vdivpd` where the
//! build's CPU level has AVX (`--cpu=x86-64-v3`;
//! [ADR-371](../../../docs/specification/adr/adr-371.md) D2: an instruction
//! of one architecture is a safe function of the backend).
//!
//! The caller is `nikaia-std`'s `simd::Fixed[f64, 4]` (Part I, ADR-377),
//! whose arithmetic calls these where `cfg` says the build enables AVX and
//! keeps its own lane-wise form everywhere else. The four instructions round
//! each lane as the scalar operation does (IEEE 754, round to nearest), so
//! the result is bit for bit the lane-wise one (ADR-377 D9).
//!
//! Why a register and not the lane-wise form: an array of four `f64` whose
//! every access is one scalar lane is split by LLVM into four scalars, and a
//! loop that carries it repacks and unpacks the vector on every step (#3857:
//! 249 instructions a step of n-body against 199 through these).
//!
//! The `unsafe` is the call of a `#[target_feature]` function (`core::arch`
//! asks for it from a function that does not list the feature, even where
//! the build enables it for every function) and the `transmute` between
//! `[f64; 4]` and `__m256d`. Every `unsafe` here, and the argument for it,
//! is listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

#[cfg(all(target_arch = "x86_64", any(test, target_feature = "avx")))]
use core::arch::x86_64::{__m256d, _mm256_add_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_sub_pd};

/// The safe functions: each lane of `a` with the same lane of `b`.
macro_rules! lanes {
    ($($name:ident $inner:ident $op:ident;)*) => {
        $(
            #[doc = concat!("Each lane of `a` `", stringify!($name), "` the same lane of `b`, as one AVX instruction.")]
            #[cfg(all(target_arch = "x86_64", target_feature = "avx"))]
            #[inline(always)]
            pub fn $name(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
                // SAFETY: the `cfg` above says the build enables AVX for
                // every function. The instruction is called here, not
                // through `$inner`: n-body counts 203.4 M instructions
                // through it against 199.4 M (#3857, 2026-12-15).
                from_register(unsafe { $op(to_register(a), to_register(b)) })
            }

            /// The instruction itself, so that a test can reach it where
            /// only the host (detected at run time) has AVX, not the build.
            #[cfg(all(test, target_arch = "x86_64"))]
            #[target_feature(enable = "avx")]
            #[inline]
            fn $inner(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
                from_register($op(to_register(a), to_register(b)))
            }
        )*
    };
}

lanes! {
    add add_avx _mm256_add_pd;
    sub sub_avx _mm256_sub_pd;
    mul mul_avx _mm256_mul_pd;
    div div_avx _mm256_div_pd;
}

/// The four lanes as one register, lane 0 lowest.
#[cfg(all(target_arch = "x86_64", any(test, target_feature = "avx")))]
#[inline(always)]
fn to_register(a: [f64; 4]) -> __m256d {
    // SAFETY: both are 32 bytes of four `f64` in lane order, and every bit
    // pattern is valid for both.
    unsafe { core::mem::transmute::<[f64; 4], __m256d>(a) }
}

/// The register back as four lanes.
#[cfg(all(target_arch = "x86_64", any(test, target_feature = "avx")))]
#[inline(always)]
fn from_register(r: __m256d) -> [f64; 4] {
    // SAFETY: as in `to_register`.
    unsafe { core::mem::transmute::<__m256d, [f64; 4]>(r) }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    extern crate std;

    /// Lanes that round, overflow, underflow, divide by zero and carry NaN,
    /// signed zeros and subnormals.
    const VALUES: [f64; 12] = [
        0.1,
        -0.0,
        0.0,
        1.0 / 3.0,
        f64::MAX,
        f64::MIN_POSITIVE,
        5e-324,
        -7.25,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        1e300,
    ];

    type Lanes = fn([f64; 4], [f64; 4]) -> [f64; 4];

    fn check(name: &str, lanes: Lanes, scalar: fn(f64, f64) -> f64) {
        for x in VALUES.windows(4) {
            for y in VALUES.windows(4).rev() {
                let a = [x[0], x[1], x[2], x[3]];
                let b = [y[0], y[1], y[2], y[3]];
                let got = lanes(a, b);
                for i in 0..4 {
                    let want = scalar(a[i], b[i]);
                    assert!(
                        got[i].to_bits() == want.to_bits() || (got[i].is_nan() && want.is_nan()),
                        "{name} {a:?} {b:?} lane {i}"
                    );
                }
            }
        }
    }

    /// Every pair of lanes against the scalar operation, bit for bit, where
    /// the host has AVX (Miri and older hosts skip it; the build's own path
    /// is checked below).
    #[test]
    fn the_instructions_round_as_the_scalars() {
        if !std::is_x86_feature_detected!("avx") {
            return;
        }
        // SAFETY (each call): the host has AVX, checked above.
        check("add", |a, b| unsafe { super::add_avx(a, b) }, |x, y| x + y);
        check("sub", |a, b| unsafe { super::sub_avx(a, b) }, |x, y| x - y);
        check("mul", |a, b| unsafe { super::mul_avx(a, b) }, |x, y| x * y);
        check("div", |a, b| unsafe { super::div_avx(a, b) }, |x, y| x / y);
    }

    /// The safe functions, where the build enables AVX
    /// (`RUSTFLAGS="-C target-cpu=x86-64-v3" cargo test`).
    #[cfg(target_feature = "avx")]
    #[test]
    fn the_build_path_rounds_as_the_scalars() {
        check("add", super::add, |x, y| x + y);
        check("sub", super::sub, |x, y| x - y);
        check("mul", super::mul, |x, y| x * y);
        check("div", super::div, |x, y| x / y);
    }
}
