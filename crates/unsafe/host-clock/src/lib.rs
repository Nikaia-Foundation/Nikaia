//! **The clocks on `wasm32-unknown`, from the host** (#4291,
//! ADR-platform-layer-v1, ADR-284 D36), and its timers (#4292, D25).
//!
//! `wasm32-unknown-unknown` has no clock of its own: the language below's
//! `Instant::now()` and `SystemTime::now()` panic there. This crate reads the
//! host's two clocks through two imports, which the library's generated `.js`
//! supplies: `env.nikaia_monotonic()`, `performance.now()`, and
//! `env.nikaia_wall()`, `Date.now()`, each in milliseconds as an `f64`. One
//! platform call each, no decision: what a reading means is `nikaia-std`'s
//! (`time.nika`'s `HostInstant`). The third import, `env.nikaia_timer(id,
//! millis)`, is how the runtime waits where a native one parks: the host
//! (`setTimeout`) calls the export `<prefix>_wake(id)` once `millis` have
//! passed (#4292).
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
        /// Asks the host to call the module's `<prefix>_wake(id)` once `millis`
        /// milliseconds have passed: `setTimeout` (#4292).
        fn nikaia_timer(id: i32, millis: f64);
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

    /// **A timer, asked of the host**: the host calls the library's
    /// `<prefix>_wake(id)` once `millis` milliseconds have passed (#4292,
    /// ADR-284 D25). It returns at once; nothing waits.
    pub fn timer(id: i32, millis: f64) {
        // SAFETY: the import takes two numbers, touches no memory of the
        // module and returns nothing.
        unsafe { nikaia_timer(id, millis) }
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use host::{monotonic, timer, wall};
