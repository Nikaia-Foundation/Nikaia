# sha256-ni

SHA-256's compression of one 64-byte block with x86-64's SHA extensions
(`sha256rnds2`, `sha256msg1`, `sha256msg2`), where the build's CPU level has
them. No dependencies, `no_std`.

```rust
// with RUSTFLAGS="-C target-cpu=native" on a machine with the SHA extensions
sha256_ni::block(&mut state, &block);
```

The caller is `nikaia-std`'s `hash::sha256_block_hardware`, a platform
primitive (ADR-platform-layer-v1), which calls this where `cfg` says the build
has the extensions. Which path a digest takes is decided in Nikaia, by
`target::has(target::Instruction::Sha256)` in a `comptime` (ADR-371 D6): the
function exists only in a build with the extensions, and nothing decides at
run time. No named x86-64 level (`x86-64-v2` to `-v4`) has them; `--cpu=native`
on a machine that does.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `block` | a call of the `#[target_feature(enable = "sha,sse2,ssse3,sse4.1")]` function `compress` | the `cfg` around it says the build enables those features for every function; `core::arch` asks for `unsafe` all the same |
| `compress`, the state loads and stores | `_mm_loadu_si128` / `_mm_storeu_si128` at the state's two 16-byte halves | `state` is a `&mut [u32; 8]`, 32 bytes; `loadu`/`storeu` need no alignment |
| `compress`, the block loads | `_mm_loadu_si128` at the block's four 16-byte quarters | `block` is a `&[u8; 64]` |
| the test `the_instructions_are_the_definition` | the same call | the test returns first where the host lacks any of the features |

## How it is checked

`cargo test` runs the instructions against the definition, a round at a time,
over 1000 random blocks, where the host has the extensions.
