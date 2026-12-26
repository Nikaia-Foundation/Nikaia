# host-random

On `wasm32-unknown`, random bytes from the host: getrandom's custom backend
(`__getrandom_v03_custom`) over one import, `env.nikaia_random(ptr, len)`.
On every other target the crate is empty. `no_std`.

A Nikaia library for `wasm32-unknown` is built with `--cfg
getrandom_backend="custom"` (`target_rustflags` in
`crates/nikaia-compiler/src/project_settings.nika`), since the target has no
source of randomness Rust knows. The generated `.js` loader supplies
`env.nikaia_random` with `crypto.getRandomValues` on the module's memory, at
most 65536 bytes per call (ADR-284 D22: a plain loader, no wasm-bindgen).
What asks for the bytes is `nikaia-std`'s `hash::Keyed` (through
`hash::random_keys`, ADR-platform-layer-v1) and `winnow-grammar`'s `ahash`
(#276). Stable Rust exports every `#[no_mangle]` symbol of a cdylib, so the
backend, and with it the import, is in every `wasm32-unknown` library that
links `nikaia-std`, whether its code asks or not (supervisor decision,
2026-12-20, #4267): the import is part of the module's interface.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `__getrandom_v03_custom` | `#[unsafe(no_mangle)]` | the name is getrandom 0.3's custom-backend symbol, which no other crate of the build defines |
| `__getrandom_v03_custom` | a call of the import `nikaia_random(dest, len)` | getrandom hands one live, writable buffer of `len` bytes at `dest`; the import writes exactly that range |

## Checks

The crate holds code only on `wasm32-unknown`, where neither the tests nor
Miri run; `scripts/check-unsafe-crates.sh` checks that it builds and lints
clean on the host. The import is exercised by
`tests/compiler/tests/wasm_library_keyed_map_is_seeded.nika` and
`wasm_library_grammar_runs_under_node.nika`, which build a library for the
target and run it under node.
