Result: partial
Files: crates/nikaia/src/build_env.rs crates/nikaia/src/host.nika crates/nikaia/src/lowered/host.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lib.rs crates/nikaia/src/emit/mod.rs crates/nikaia/contracts/crate.contracts tests/compiler/own_rust/built/nikaia.toml tests/compiler/own_rust/built/rust/lib.rs tests/compiler/own_rust/built/rust/build_env.rs tests/compiler/own_rust/built/src/built.nika tests/compiler/own_rust/built/contracts/crate.contracts tests/compiler/own_rust/built/contracts/crate.derived tests/compiler/tests/a_package_reads_a_build_constant_through_its_own_rust.nika tests/compiler/tests/a_package_reads_a_build_constant_through_its_own_rust.stdout
Commit: Build constants through one Rust accessor each, described in crate.contracts (ADR-host-primitives-v1 D1)
Body: crates/nikaia gains build_env.rs (env! of each build.rs value, the platform primitive of ADR-platform-layer-v1) described in its crate.contracts; host.nika reads the host target through it and emit::host_target calls that. A test package own_rust/built reads CARGO_PKG_VERSION the same way.
Part: #4181
Changelog: none
Reviewed: 4940c8ec92ea0de7ca024da7a7defeaf49fd970caf281a5d36ca1e53045b0e77
Pushed: local a27cf911b5ba590fb21d7b10812bc0fb86c75bff
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
