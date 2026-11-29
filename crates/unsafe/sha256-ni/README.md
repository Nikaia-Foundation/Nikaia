# sha256-ni

SHA-256's compression of one 64-byte block with x86-64's SHA extensions
(`sha256rnds2`, `sha256msg1`, `sha256msg2`), where the running machine has
them. No dependencies.

```rust
if sha256_ni::available() {
    sha256_ni::block(&mut state, &block);
}
```

The caller is `nikaia-std`'s `hash::sha256_block_hardware`, a platform
primitive (ADR-platform-layer-v1). Which path a digest takes is decided in
Nikaia after asking `hash::sha256_hardware()`, which is `available()`.

Status: prototype. Whether the path is chosen at run time (as here) or by the
build's CPU level (as `crc32c` does, ADR-371) is open.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `block` | a call of the `#[target_feature(enable = "sha,sse2,ssse3,sse4.1")]` function `compress` | `block` asserts `available()` first, which checks every one of those features at run time |
| `compress`, the state loads and stores | `_mm_loadu_si128` / `_mm_storeu_si128` at the state's two 16-byte halves | `state` is a `&mut [u32; 8]`, 32 bytes; `loadu`/`storeu` need no alignment |
| `compress`, the block loads | `_mm_loadu_si128` at the block's four 16-byte quarters | `block` is a `&[u8; 64]` |
