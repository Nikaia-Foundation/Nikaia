//! **`std::hint`** ([ADR-hint-here-v1](../../../docs/specification/adr/adr-hint-here-v1.md)):
//! what a program says to the code generator that changes no value.
//!
//! A platform primitive (ADR-platform-layer-v1): the entry in
//! `std.contracts` is its meaning, `register_hint` its one `asm!`, and the
//! checker says which values it takes (`NK1420`, D3).

/// **A value one register of the target holds** (D3): a number, a `bool`, or
/// a `simd::Fixed` (`simd.rs`).
pub trait OneRegister: Copy {
    /// The value is computed by here.
    fn here(self);
}

macro_rules! one_register {
    ($($t:ty)*) => {
        $(
            impl OneRegister for $t {
                #[inline(always)]
                fn here(self) {
                    register_hint::Word::here(self);
                }
            }
        )*
    };
}

one_register! { i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64 bool }

/// A view of one: the value it views.
impl<T: OneRegister> OneRegister for &T {
    #[inline(always)]
    fn here(self) {
        (*self).here();
    }
}

/// **`hint::here(value)`**: `value` is computed by this point of the program
/// (D1).
#[inline(always)]
pub fn here<T: OneRegister>(value: T) {
    value.here();
}
