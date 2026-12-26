//! The tests that stood inside `crates/nikaia/src`. Here the library is
//! compiled once: a `#[cfg(test)]` module in it makes cargo compile the whole
//! crate a second time (`[lib] test = false` in `Cargo.toml`).

mod baton;
mod cexport;
mod diagnostics;
mod emit;
mod manifest;
mod project;
mod proofs;
mod specbook;
mod sysroot;
