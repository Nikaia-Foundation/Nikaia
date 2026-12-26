# proven-index

An element of a slice read or written, or a run of it cut or read as an array,
without the bounds check, at a position the caller has proved is inside; an
item or a run of items appended to a list without its growth path, where the
caller has proved the list has the room; and a
whole number's `+`, `-`, `*`, shift or negation without its check, where the
caller has proved it stays inside its type. No dependencies, `no_std` with
`alloc`.

```rust
let items = [10, 20, 30];
for at in 0..items.len() {
    // SAFETY: `at` runs over the length.
    let item = unsafe { proven_index::read(&items, at) };
    assert_eq!(*item, items[at]);
}
```

The caller is the code the Nikaia compiler generates, at an index its
`--checks=proven-bounds-checks` pass proved inside: by a loop over the
list's own length whose body cannot change that length (`basic`), or by a
certificate of the solver that its checker accepted (`aggressive`) -
[ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md). The argument for each
call is the proof; this crate holds the one operation the proof licenses.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `read` | `get_unchecked` | the caller guarantees `at < items.len()`; a debug build asserts it |
| `cut` | `get_unchecked(start..end)` | the caller guarantees `start <= end <= items.len()`; a debug build asserts it |
| `text_cut`, `text_from` | `str::get_unchecked` | the caller guarantees both ends are boundaries of the text, `start <= end` (the compiler followed each position to that text, unchanged since it was taken, ADR-text-positions-v3 D8, D9); a debug build asserts it with `is_char_boundary` |
| `array` | `assert_unchecked` that the `N` from `at` are inside, then the checked cut `items[at..at + N]` as a `&[T; N]` (the checks fold away) | the caller guarantees `at + N <= items.len()`; a debug build asserts it |
| `lanes` | `items.as_ptr().add(at)` cast to `&[T; N]`, for a vector's load (the checked cut's checks do not fold in the map table's probe loop, #4175) | the caller guarantees `at + N <= items.len()`, and `[T; N]` has the layout of `N` consecutive `T`; a debug build asserts it |
| `slot` | `get_unchecked_mut` | the same guarantee, through `&mut` |
| `Whole::unchecked`, through `add`, `sub`, `mul` | `unchecked_add`, `unchecked_sub`, `unchecked_mul` | the caller guarantees the operation does not overflow its type; a debug build asserts it with `checked_*` |
| `Whole::unchecked_shift`, through `shl`, `shr` | `assert_unchecked(k < BITS)` before `wrapping_shl`, `wrapping_shr` | the caller guarantees the count is below the type's width; a debug build asserts it |
| `Signed::unchecked_negation`, through `neg` | `0.unchecked_sub(a)` | the caller guarantees `a` is not the type's least value, so `0 - a` does not overflow; a debug build asserts it with `checked_neg` |
| `copy` | `copy_nonoverlapping` of `end - start` items to `start` | the caller guarantees `start <= end <= into.len()` and `items.len() == end - start`; `into` is `&mut` and `items` `&`, so they do not overlap; a debug build asserts the bounds |
| `write` | a store through `slot` | `slot`'s guarantee; the old element is dropped by the assignment, as `items[at] = value` drops it |
| `push` | a write at `start().add(len)`, then `set_length(len + 1)` | the caller guarantees `len < room`, so the slot lies inside the allocation (`Room`'s guarantee) and holds no item; the value is written before the length counts it, so the length never runs ahead of what is written and no unwritten slot is ever readable; a debug build asserts the room |
| `extend` | `copy_nonoverlapping` of `more.len()` items to `start().add(len)`, then `set_length(len + more.len())` | the caller guarantees `more.len() <= room - len`; `items` is `&mut` and `more` `&`, so they do not overlap; `T: Copy` drops nothing; the items are written before the length grows by exactly their count, so nothing is filled ahead and no unwritten slot is ever readable; a debug build asserts the room |
| `unsafe trait Room`, `impl Room for Vec` | `set_len` | each method is `Vec`'s own, so `Vec` meets the trait's guarantee; another list type (`task-block`'s `List`) implements it where its own `unsafe` is argued |

## Kani's proofs

`src/proofs.rs`, under `cargo kani` (`cfg(kani)`): under each function's
stated precondition, the unchecked operation gives what the checked one
gives, and Kani finds no undefined behaviour on the way (a pointer outside
its allocation, an `unchecked_*` that overflows, a false
`assert_unchecked`). Every value is any value Kani can choose, within these
bounds:

| harness | what it checks | bound |
| :--- | :--- | :--- |
| `read_is_the_checked_index` | `read` is `&items[at]` | slices of `u8`, up to 8 long, every `at` inside |
| `cut_is_the_checked_cut` | `cut` is `&items[start..end]` | up to 8 long, every `start <= end` inside |
| `array_is_the_checked_run`, `array_mut_is_the_checked_run` | `array`, `array_mut` of 4 is `items[at..at + 4]`, and a store through it lands there | up to 8 long, every `at` with 4 inside |
| `lanes_is_the_checked_run` | `lanes` of 4 is `items[at..at + 4]` | up to 8 long, every `at` with 4 inside |
| `slot_and_write_are_the_checked_store` | `write` is `items[at] = value`; a store through `slot` lands at `at` | up to 8 long, every `at` inside, every value |
| `copy_is_the_checked_copy` | `copy` is `copy_from_slice` into `start..end` | up to 8 long, every `start <= end` inside |
| `text_cut_is_the_checked_cut`, `text_from_is_the_checked_cut` | `text_cut`, `text_from` are `&text[start..end]`, `&text[start..]` | every UTF-8 text up to 8 bytes, every pair of its boundaries |
| `push_is_the_checked_push`, `extend_is_the_checked_extend` | `push`, `extend` into a `Vec` leave what `Vec::push`, `extend_from_slice` leave | a `Vec<u8>` with room for 4, every length below the room, up to 4 items more |
| `<width>::add_is_the_checked_add`, `sub_…`, `mul_…` | `add`, `sub`, `mul` are `checked_*` where it is `Some` | every pair of operands, for each of the twelve integer types (no bound) |
| `<width>::shl_is_the_checked_shl`, `shr_…` | `shl`, `shr` are `checked_sh*` | every operand, every count below the width, each type (no bound) |
| `neg_<type>` | `neg` is `checked_neg` | every operand but the least, each signed type (no bound) |

The arithmetic harnesses cover every operand; the index harnesses cover
every length and position up to their bound.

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
