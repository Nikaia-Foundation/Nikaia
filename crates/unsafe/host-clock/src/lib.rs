//! **The clocks on `wasm32-unknown`, from the host** (#4291,
//! ADR-platform-layer-v1, ADR-284 D36).
//!
//! `wasm32-unknown-unknown` has no clock of its own: the language below's
//! `Instant::now()` and `SystemTime::now()` panic there. This crate reads the
//! host's two clocks through two imports, which the library's generated `.js`
//! supplies: `env.nikaia_monotonic()`, `performance.now()`, and
//! `env.nikaia_wall()`, `Date.now()`, each in milliseconds as an `f64`. One
//! platform call each, no decision: what a reading means is `nikaia-std`'s
//! (`time.nika`'s `HostInstant`).
//!
//! The imports are plain, with no `#[no_mangle]` export behind them, so the
//! linker keeps one only in a module whose code reads that clock. On every
//! other target the crate is empty.
#![no_std]

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod host {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        /// The host's monotonic clock in milliseconds: `performance.now()`.
        fn nikaia_monotonic() -> f64;
        /// The host's wall clock in milliseconds since the Unix epoch:
        /// `Date.now()`.
        fn nikaia_wall() -> f64;
    }

    /// **The monotonic clock, read**: milliseconds since the host's origin,
    /// never going back within the instance.
    pub fn monotonic() -> f64 {
        // SAFETY: the import takes nothing and touches no memory of the
        // module; it hands back a number.
        unsafe { nikaia_monotonic() }
    }

    /// **The wall clock, read**: milliseconds since the Unix epoch.
    pub fn wall() -> f64 {
        // SAFETY: as `monotonic`.
        unsafe { nikaia_wall() }
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use host::{monotonic, wall};
