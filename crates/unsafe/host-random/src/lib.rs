//! **Random bytes on `wasm32-unknown`, from the host** (#276,
//! ADR-platform-layer-v1, ADR-284 D22).
//!
//! `wasm32-unknown-unknown` has no source of randomness of its own, and a
//! Nikaia library for it is built with `--cfg getrandom_backend="custom"`
//! (`target_rustflags`, `project_settings.nika`). This crate is that custom
//! backend: getrandom's `__getrandom_v03_custom` fills the bytes asked for
//! through one import, `env.nikaia_random(ptr, len)`, which the library's
//! generated `.js` supplies with `crypto.getRandomValues` on the module's
//! memory. One platform call, no decision: what the bytes are for is the
//! caller's (`nikaia-std`'s `hash::Keyed`, `winnow-grammar`'s `ahash`).
//!
//! Stable Rust exports every `#[no_mangle]` symbol of a cdylib, so every
//! `wasm32-unknown` library that links `nikaia-std` imports
//! `env.nikaia_random`, whether its code asks for bytes or not (supervisor
//! decision, 2026-12-20, #4267). On every other target the crate is empty.
#![no_std]

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod host {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        /// Fills `len` bytes at `ptr` with random bytes: the `.js` loader's
        /// `crypto.getRandomValues` over the module's memory.
        fn nikaia_random(ptr: *mut u8, len: usize);
    }

    /// **getrandom's custom backend** (getrandom 0.3, `src/backends/custom.rs`):
    /// the name and signature it declares and calls for every request.
    ///
    /// # Safety
    ///
    /// getrandom hands `dest` and `len` of one live, writable buffer.
    #[unsafe(no_mangle)]
    unsafe extern "Rust" fn __getrandom_v03_custom(
        dest: *mut u8,
        len: usize,
    ) -> Result<(), getrandom::Error> {
        // SAFETY: `dest..dest + len` is the buffer getrandom asks to fill,
        // and the import writes exactly that range of the module's memory.
        unsafe { nikaia_random(dest, len) };
        Ok(())
    }
}
