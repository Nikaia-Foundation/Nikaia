//! **An empty register barrier**: the value handed in is computed by this
//! point of the program, and nothing else happens
//! ([ADR-hint-here-v1](../../../docs/specification/adr/adr-hint-here-v1.md) D2,
//! [ADR-platform-layer-v1](../../../docs/specification/adr/adr-platform-layer-v1.md)).
//!
//! The caller is `nikaia-std`'s `hint::here`. Each function is one `asm!`
//! whose text is a comment and whose one operand is the value in a register,
//! so the code generator has to have computed it there; it may keep every
//! other value where it likes (`nomem`, `nostack`, `preserves_flags`).
//!
//! On a target with no inline assembly (wasm32), and under Miri, which runs
//! none, each function is empty: the barrier places work and changes no
//! value (D4).
//!
//! Every `unsafe` here, and the argument for it, is listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

/// The bytes one vector register of the build's target holds (D3).
pub const VECTOR_BYTES: usize = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
    32
} else {
    16
};

mod sealed {
    pub trait Sealed {}
}

/// **A number of one register**: an integer or a `bool` in a general one, a
/// float in a vector one.
/// Every type here is plain bytes with none left uninitialized, which
/// [`vector`] rests on, so the trait is sealed.
pub trait Word: Copy + sealed::Sealed {
    /// The value is computed by here.
    fn here(self);
}

macro_rules! word {
    ($($t:ty: $class:ident),* $(,)?) => {
        $(
            impl sealed::Sealed for $t {}
            impl Word for $t {
                #[inline(always)]
                fn here(self) {
                    // SAFETY: the text is a comment, so no instruction runs;
                    // the options say what an empty text does.
                    #[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
                    #[allow(asm_sub_register)]
                    unsafe {
                        core::arch::asm!(
                            "/* {0} */",
                            in($class) self,
                            options(nomem, nostack, preserves_flags)
                        );
                    }
                }
            }
        )*
    };
}

word! {
    i16: reg, u16: reg, i32: reg, u32: reg, i64: reg, u64: reg,
    isize: reg, usize: reg,
}
// A float lives in a vector register; `reg` would move it out first.
#[cfg(target_arch = "x86_64")]
word! { f32: xmm_reg, f64: xmm_reg }
#[cfg(target_arch = "aarch64")]
word! { f32: vreg, f64: vreg }
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
word! { f32: reg, f64: reg }
// A byte has a register class of its own on x86-64.
#[cfg(target_arch = "x86_64")]
word! { i8: reg_byte, u8: reg_byte }
#[cfg(not(target_arch = "x86_64"))]
word! { i8: reg, u8: reg }

impl sealed::Sealed for bool {}
impl Word for bool {
    #[inline(always)]
    fn here(self) {
        u8::from(self).here();
    }
}

/// One `asm!` of a vector register: `$lanes` read as the register type `$as`.
#[cfg(all(
    any(
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(target_arch = "aarch64", target_feature = "neon")
    ),
    not(miri)
))]
macro_rules! in_vector {
    ($class:ident, $as:ty, $lanes:expr) => {{
        // SAFETY: the caller's `match` says `$lanes` is as many bytes as
        // `$as`, every one initialized (`Word` is sealed), and `$as` takes
        // any bits. The text is a comment, so no instruction runs.
        #[allow(asm_sub_register)]
        unsafe {
            let register = core::mem::transmute_copy::<[T; N], $as>($lanes);
            core::arch::asm!(
                "/* {0} */",
                in($class) register,
                options(nomem, nostack, preserves_flags)
            );
        }
    }};
}

/// **The `N` lanes are computed by here, in one vector register.** Lanes of
/// more bytes than [`VECTOR_BYTES`], or of a count no register is read as,
/// do not compile, on any target (D3, D4).
#[inline(always)]
pub fn vector<T: Word, const N: usize>(lanes: [T; N]) {
    const {
        let bytes = core::mem::size_of::<[T; N]>();
        assert!(
            bytes >= 2 && bytes.is_power_of_two() && bytes <= VECTOR_BYTES,
            "one vector register holds the lanes"
        );
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(miri)))]
    match core::mem::size_of::<[T; N]>() {
        #[cfg(target_feature = "avx2")]
        32 => in_vector!(ymm_reg, core::arch::x86_64::__m256i, &lanes),
        16 => in_vector!(xmm_reg, core::arch::x86_64::__m128i, &lanes),
        8 => in_vector!(xmm_reg, f64, &lanes),
        4 => in_vector!(xmm_reg, f32, &lanes),
        _ => in_vector!(reg, i16, &lanes),
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon", not(miri)))]
    match core::mem::size_of::<[T; N]>() {
        16 => in_vector!(vreg, core::arch::aarch64::uint8x16_t, &lanes),
        8 => in_vector!(vreg, f64, &lanes),
        4 => in_vector!(vreg, f32, &lanes),
        _ => in_vector!(vreg, i16, &lanes),
    }
    let _ = lanes;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each type and each width goes through its register class.
    #[test]
    fn every_class_takes_its_values() {
        (-1i8).here();
        1u8.here();
        (-1i16).here();
        1u16.here();
        (-1i32).here();
        1u32.here();
        (-1i64).here();
        1u64.here();
        (-1isize).here();
        1usize.here();
        1.5f32.here();
        1.5f64.here();
        true.here();
        vector([1u8; 2]);
        vector([1u8; 4]);
        vector([1.5f32; 2]);
        vector([1u8; 16]);
        vector([1.5f64; 2]);
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
        vector([1u8; 32]);
    }
}
