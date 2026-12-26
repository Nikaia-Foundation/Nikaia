# Building with a chosen Rust version

Nikaia hands the Rust it writes to the Rust compiler, so every build uses some
Rust toolchain. Usually that is the current stable release, and nothing needs
to be chosen. This page is for the cases where it matters which one: checking
that something works on the oldest supported Rust, or reproducing a failure on
an older one.

## The repository pins `stable`

`rust-toolchain.toml` at the root of the repository names the channel
`stable`. Inside the repository that file wins over `rustup default`: rustup
fetches and uses the newest stable release even if you chose another version.
A check meant for an older Rust then quietly runs on the newest one.

## Naming a version

Name the version on the command line, which wins over the file:

```sh
rustup toolchain install 1.96.0 --profile minimal
cargo +1.96.0 build --release -p nikaia           # the compiler itself on Rust 1.96
RUSTUP_TOOLCHAIN=1.96.0 nikaia run hello.nika     # a program built on Rust 1.96
RUSTUP_TOOLCHAIN=1.96.0 rustc --version           # check which Rust that is
```

Check the version under the same setting before trusting a result.

## The oldest supported Rust

The oldest Rust that the compiler, `std` and the code it writes build with is
1.96 ([ADR-305](../docs/specification/adr/adr-305.md)). An older toolchain is
refused before `cargo` runs:

```text
Error: this toolchain is rustc 1.95, and the Rust this compiler emits needs 1.96 or newer.
```
