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
| `same`, under Kani only | a `TypeId` transmuted to its array of pointers | a `TypeId` is 16 bytes of initialised data made of those pointers; they are compared, never followed (#2732) |
| `bytes`, `str` | `transmute_copy` of `&T` to `&str` | reached only where `T`'s id is `str`'s, so `&T` is `&str`, metadata included |
| `bytes`, the sized types | `*const T` read as `*const U` for `U` one of `&str`, `String`, `&String`, `Box<str>`, `Rc<str>`, `Arc<str>`, `Cow<str>` | reached only where `T`'s id is `U`'s: the same type up to a lifetime inside it, which changes no layout; the bytes handed back are borrowed for the borrow of `x`, which the referent outlives |
| `text` | `from_utf8_unchecked` of what `bytes` answers | `bytes` answers only for the text types, with the bytes of their `str`, which are UTF-8 |
| `cast_ref` | `*const T` read as `*const U` for a `U: 'static` | reached only where `T`'s id is `U`'s; `U` has no lifetime the id could leave out, so `T` is `U`, and the borrow handed back is that of `x` (ADR-type-kinds-v1 D11) |
| `hand` | `transmute_copy` of a `U: Copy + 'static` to `T` | reached only where `T`'s id is `U`'s, so `T` is `U`; `U` is `Copy`, nothing is dropped twice (ADR-type-kinds-v1 D10) |
| `slice_bytes`, `[u8]` | `transmute_copy` of `&T` to `&[u8]` | reached only where `T`'s id is `[u8]`'s, so `&T` is `&[u8]`, metadata included |
| `slice_bytes`, the sized types | `*const T` read as `*const U` for `U` one of `&[u8]`, `Vec<u8>`, `&Vec<u8>`, `Box<[u8]>` | as for `bytes`'s sized types |

## Kani's proofs

`src/proofs.rs`, under `cargo kani` (`cfg(kani)`): for each key type the
crate knows, the bytes read back are the key's own, the same address and
length, and the type is the kind it says.

| harness | what it checks | bound |
| :--- | :--- | :--- |
| `borrowed_text_reads_as_its_own_bytes` | `bytes`, `text` of `str`, `&str`, `Cow::Borrowed` are the text's own; `slice_bytes` is `None` | every UTF-8 text up to 4 bytes |
| `owned_text_reads_as_its_own_bytes` | the same of `String`, `&String`, `Box<str>`, `Rc<str>`, `Arc<str>`, `Cow::Owned` | every UTF-8 text up to 4 bytes |
| `byte_runs_read_as_their_own_bytes` | `slice_bytes` of `[u8]`, `&[u8]`, `Vec<u8>`, `&Vec<u8>`, `Box<[u8]>` are the run's own; `bytes` is `None` | every run up to 4 bytes |
| `other_types_read_as_none` | `u32`, `[u8; 4]`, `Vec<char>` are neither | every value |
| `cast_ref_and_hand_give_the_value_back` | `cast_ref::<u64>` and `hand::<u64>` give the value back, `None` for another type | every `u64` |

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
