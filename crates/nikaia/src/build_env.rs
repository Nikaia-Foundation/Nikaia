//! **The values `build.rs` fixes when Cargo builds this crate**
//! (ADR-host-primitives-v1 D1): one accessor per value, `env!` inside,
//! described in `contracts/crate.contracts` so the crate's Nikaia reads them.
//! Each is the one place its value enters; no decision is made here.

/// The triple this compiler is built for, which is the machine it runs on
/// (`TARGET` of the build script).
pub fn host_triple() -> String {
    env!("NIKAIA_HOST_TRIPLE").to_string()
}

/// `rustc --version` of the toolchain that built this compiler, or
/// `unknown` where the build script could not ask it (ADR-021 D2).
pub fn rustc_version() -> String {
    env!("NIKAIA_RUSTC_VERSION").to_string()
}

/// The `rustc` Cargo built this compiler with (`RUSTC`, else `rustc`).
pub fn rustc() -> String {
    env!("NIKAIA_RUSTC").to_string()
}

/// The fingerprint `build.rs` takes of the sources that decide what this
/// compiler emits (ADR-021 D3); `crate::compiler_identity` adds the lowered
/// sets' digests.
pub fn compiler_fingerprint() -> String {
    env!("NIKAIA_COMPILER").to_string()
}

/// The digest `build.rs` takes of the Rust and the ledgers below `crates/`
/// (ADR-prover-loops-v1 D19).
pub fn sources() -> String {
    env!("NIKAIA_SOURCES").to_string()
}

/// The name of the compiler's lowered set this binary holds.
pub fn lowered_digest() -> String {
    nikaia_compiler::LOWERED_DIGEST.to_string()
}

/// The workspace's `winnow` dependency, as one inline-table line
/// (ADR-002 D4): what a generated `Cargo.toml` declares.
pub fn runtime_winnow() -> String {
    env!("NIKAIA_RUNTIME_WINNOW").to_string()
}

/// The workspace's `winnow-grammar` dependency, as one inline-table line.
pub fn runtime_winnow_grammar() -> String {
    env!("NIKAIA_RUNTIME_WINNOW_GRAMMAR").to_string()
}
