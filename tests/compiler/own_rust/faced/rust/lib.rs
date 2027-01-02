//! The hand-written root of `nikaia_faced` (ADR-rust-boundary-1 D23).

pub use crate::facade::greeting;

mod facade;

mod private {
    pub trait Sealed {}
}
