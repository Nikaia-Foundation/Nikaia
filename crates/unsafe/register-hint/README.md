# register-hint

An empty register barrier: the value handed in is computed by this point of
the program. It emits no instruction of its own. No dependencies, `no_std`.

```rust
use register_hint::Word;
1i64.here();                      // in a general register
register_hint::vector([1u8; 16]); // in one vector register
```

The caller is `nikaia-std`'s `hint::here`
([ADR-hint-here-v1](../../../docs/specification/adr/adr-hint-here-v1.md) D2, a
primitive of [ADR-platform-layer-v1](../../../docs/specification/adr/adr-platform-layer-v1.md)).

Why: LLVM's MachineSink moves a computation past a loop when only the code
after the loop uses it, and the copy that keeps its inputs alive across the
loop can cost more than it saves (#4603, fannkuch-redux). `black_box` may
store the value to memory and counted worse; a value in a register is all
this asks for.

On a target other than x86-64 and aarch64 (wasm32 has no inline assembly),
and under Miri, every function is empty: the barrier changes no value, only
where the work is placed (D4). A vector wider than the target's register does
not compile on any target.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `Word::here` of each number | an `asm!` with the value as its one register input | its text is a comment, so no instruction runs: no memory, no stack and no flag is touched, as `nomem`, `nostack` and `preserves_flags` say |
| `vector` (`in_vector!`) | the same `asm!`, and a `transmute_copy` of the lanes to the register's type | the `match` on the lanes' size picks a type of exactly that size; `Word` is sealed over numbers, whose bytes are all initialized, and the register types take any bits |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
RUSTFLAGS="-C target-cpu=x86-64-v3" cargo test   # the 32-byte register
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                         # the empty bodies only
```

Miri runs no inline assembly, so it sees the empty bodies. `scripts/check-unsafe-crates.sh`
runs these (but the `x86-64-v3` one) for every crate under `crates/unsafe/`,
and CI runs that script.
