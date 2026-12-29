/// The version Cargo built this crate as.
pub fn package_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
