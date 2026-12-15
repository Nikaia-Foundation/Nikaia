# float-lanes

Four `f64` lanes added, subtracted, multiplied or divided as one AVX register
(`vaddpd`, `vsubpd`, `vmulpd`, `vdivpd`) where the build's CPU level has it.
No dependencies, `no_std`.

```rust
// with RUSTFLAGS="-C target-cpu=x86-64-v3"
assert_eq!(float_lanes::add([1.0, 2.0, 3.0, 4.0], [0.5; 4]), [1.5, 2.5, 3.5, 4.5]);
assert_eq!(float_lanes::div([1.0; 4], [2.0; 4]), [0.5; 4]);
```

The caller is `nikaia-std`'s `simd::Fixed[f64, 4]` (Part I, ADR-377;
[ADR-371](../../../docs/specification/adr/adr-371.md) D2), whose `+`, `-`,
`*` and `/` call this where `cfg` says the build has AVX (`--cpu=x86-64-v3`);
everywhere else it keeps its own lane-wise form. The four instructions round
each lane as the scalar operation does, so the result is the same bit for bit
(ADR-377 D9). The functions exist only in a build with AVX: nothing decides at
run time.

Why: LLVM splits an array of four `f64` whose every access is one lane into
four scalars, and a loop that carries it repacks and unpacks the vector on
every step; one whole-register access keeps it a vector (#3857, n-body: 249
instructions a step against 199).

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `add`, `sub`, `mul`, `div` | a call of `_mm256_add_pd`, `_mm256_sub_pd`, `_mm256_mul_pd`, `_mm256_div_pd` (the tests reach the same through `add_avx` and its twins, which enable AVX themselves) | the `cfg` around each says the build enables AVX for every function; `core::arch` asks for `unsafe` all the same |
| `to_register`, `from_register` | `transmute` between `[f64; 4]` and `__m256d` | both are 32 bytes holding four `f64` in lane order, and every bit pattern is valid for both |
| the test `the_instructions_round_as_the_scalars` | the calls of the `*_avx` functions | the test returns first where `is_x86_feature_detected!("avx")` is false |

The four intrinsics touch no memory: the only condition is the instruction's
presence.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
RUSTFLAGS="-C target-cpu=x86-64-v3" cargo test   # the build's own path
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

`scripts/check-unsafe-crates.sh` runs these (but the `x86-64-v3` one) for
every crate under `crates/unsafe/`, and CI runs that script.
