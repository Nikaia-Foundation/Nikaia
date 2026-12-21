//! **A whole file, read or written by the host, on `wasm32-unknown`**
//! (#4338, ADR-platform-layer-v1, ADR-284).
//!
//! `wasm32-unknown-unknown` has no file system of its own. This crate asks
//! the host for one through a single import, `env.nikaia_io(id, kind,
//! path_at, path_len, data_at, data_len, flags)`, which the library's
//! generated `.js` supplies over the origin private file system (OPFS). One
//! platform call, no decision: which name is asked, and whether it may be
//! (a name that leaves its root), is `nikaia-std`'s (`fs.rs`, `rt::hosted`).
//! The host answers later through the export `<prefix>_io_done(id, status,
//! at, len)`; a read's bytes come in memory the host took with
//! `<prefix>_alloc`, which the module owns from then on.
//!
//! The import is plain, with no `#[no_mangle]` export behind it, so the
//! linker keeps it only in a module whose code reads or writes a file. On
//! every other target the crate is empty.
//!
//! **Standard output and standard error go to the host too** (#4380): the
//! bytes the runtime's buffer would write are handed to the import
//! `env.nikaia_write(stream, at, len)`, synchronously; the `.js` writes them
//! to `console.log` / `console.error` by line, or to `load`'s `stdout` /
//! `stderr`. When to write, and what, stays `nikaia-std`'s buffer's
//! (ADR-output-buffering-v1).
#![no_std]

/// The kind of a read: the whole file, handed back.
pub const READ: i32 = 0;
/// The kind of a write: the bytes given, written to the file.
pub const WRITE: i32 = 1;
/// A write's flag: add to the end instead of replacing the file.
pub const APPEND: i32 = 1;
/// A write's flag: make the file when it is missing.
pub const CREATE: i32 = 2;

/// The status of an answer that succeeded.
pub const OK: i32 = 0;
/// No such file or directory (the WASI `ENOENT`).
pub const NOT_FOUND: i32 = 44;
/// The host refused it (the WASI `EACCES`).
pub const PERMISSION: i32 = 2;
/// The file exists already (the WASI `EEXIST`).
pub const EXISTS: i32 = 20;

/// The stream of a write: standard output.
pub const STDOUT: i32 = 1;
/// The stream of a write: standard error.
pub const STDERR: i32 = 2;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod host {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        /// Asks the host to read or write the file `path` (UTF-8, `/`
        /// between the names, from the storage's root), and to answer with
        /// the module's `<prefix>_io_done(id, ...)` once it is done. The host
        /// copies `path` and `data` before it returns.
        fn nikaia_io(
            id: i32,
            kind: i32,
            path_at: i32,
            path_len: i32,
            data_at: i32,
            data_len: i32,
            flags: i32,
        );

        /// Hands the host `len` bytes at `at` of the stream `stream`
        /// (`STDOUT` or `STDERR`). The host decodes them before it returns
        /// (#4380).
        fn nikaia_write(stream: i32, at: i32, len: i32);
    }

    /// **Bytes of standard output or standard error, handed to the host**
    /// (#4380): `stream` is `STDOUT` or `STDERR`. Synchronous: the host has
    /// taken them when it returns.
    pub fn write(stream: i32, bytes: &[u8]) {
        // SAFETY: the slice is live for the call, and the host only reads it
        // before it returns (the import's contract, kept by the generated
        // `.js`); on wasm32 an address and a length fit an `i32`.
        unsafe { nikaia_write(stream, bytes.as_ptr() as usize as i32, bytes.len() as i32) }
    }

    /// **A read or a write, asked of the host**: `kind` is `READ` or
    /// `WRITE`, `flags` the write's `APPEND` and `CREATE` and, from bit 8
    /// up, how many of the path's leading names are the root. The host
    /// calls `<prefix>_io_done(id, status, at, len)` once it is done. It
    /// returns at once; nothing waits.
    pub fn submit(id: i32, kind: i32, path: &[u8], data: &[u8], flags: i32) {
        // SAFETY: both slices are live for the call, and the host only
        // copies them out of the module's memory before it returns (the
        // import's contract, kept by the generated `.js`); it writes
        // nothing into the module's memory here. On wasm32 an address and
        // a length fit an `i32`.
        unsafe {
            nikaia_io(
                id,
                kind,
                path.as_ptr() as usize as i32,
                path.len() as i32,
                data.as_ptr() as usize as i32,
                data.len() as i32,
                flags,
            )
        }
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use host::{submit, write};
