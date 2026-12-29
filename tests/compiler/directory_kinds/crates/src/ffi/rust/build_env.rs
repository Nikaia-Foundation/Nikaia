//! The values fixed when this crate is built, one accessor each
//! (ADR-host-primitives-v1 D1): `env!` stays in Rust, the use is Nikaia.

/// The package version Cargo built this crate as.
pub(crate) fn package_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
