# text-key

Whether a key type is text or a run of bytes, decided per type when
compiling, and the key's bytes where it is. No dependencies, `no_std` with `alloc`.

```rust
assert_eq!(text_key::bytes(&"Hamburg"), Some(&b"Hamburg"[..]));
assert_eq!(text_key::bytes(&String::from("x")), Some(&b"x"[..]));
assert_eq!(text_key::bytes(&7_i64), None);
assert_eq!(text_key::slice_bytes(&&b"ab"[..]), Some(&b"ab"[..]));
assert!(text_key::is_slice::<Vec<u8>>());
assert!(text_key::same::<&'static str, &str>());
```

The caller is `nikaia-std`'s map (`src/map.rs`,
[ADR-grammar-lowering-v1](../../../docs/specification/adr/adr-grammar-lowering-v1.md) D5): one type for every
key, which hashes and compares a text key (`str`, `&str`, `String`,
`&String`, `Box<str>`, `Rc<str>`, `Arc<str>`, `Cow<str>`) or a run of bytes
(`[u8]`, `&[u8]`, `Vec<u8>`, `&Vec<u8>`, `Box<[u8]>`) a word at a time instead
of through `==`, a call of `memcmp`. A run of bytes hashes as `[u8]`'s `Hash`
does, its length first (`is_slice`). Rust has no
specialisation, so the answer is a comparison of two type ids, constants once
the call is inlined. The type id of a type that may hold a lifetime is taken
as `dtolnay`'s `typeid` crate takes it.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `of` | a `&dyn NonStaticAny` transmuted to `&'static dyn NonStaticAny` | only the trait object's lifetime bound changes; the object is a `PhantomData` (no value), and the one call made through it returns a `TypeId`, which holds no reference |
| `bytes`, `str` | `transmute_copy` of `&T` to `&str` | reached only where `T`'s id is `str`'s, so `&T` is `&str`, metadata included |
| `bytes`, the sized types | `*const T` read as `*const U` for `U` one of `&str`, `String`, `&String`, `Box<str>`, `Rc<str>`, `Arc<str>`, `Cow<str>` | reached only where `T`'s id is `U`'s: the same type up to a lifetime inside it, which changes no layout; the bytes handed back are borrowed for the borrow of `x`, which the referent outlives |
| `text` | `from_utf8_unchecked` of what `bytes` answers | `bytes` answers only for the text types, with the bytes of their `str`, which are UTF-8 |
| `cast_ref` | `*const T` read as `*const U` for a `U: 'static` | reached only where `T`'s id is `U`'s; `U` has no lifetime the id could leave out, so `T` is `U`, and the borrow handed back is that of `x` (ADR-type-kinds-v1 D11) |
| `hand` | `transmute_copy` of a `U: Copy + 'static` to `T` | reached only where `T`'s id is `U`'s, so `T` is `U`; `U` is `Copy`, nothing is dropped twice (ADR-type-kinds-v1 D10) |
| `slice_bytes`, `[u8]` | `transmute_copy` of `&T` to `&[u8]` | reached only where `T`'s id is `[u8]`'s, so `&T` is `&[u8]`, metadata included |
| `slice_bytes`, the sized types | `*const T` read as `*const U` for `U` one of `&[u8]`, `Vec<u8>`, `&Vec<u8>`, `Box<[u8]>` | as for `bytes`'s sized types |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
