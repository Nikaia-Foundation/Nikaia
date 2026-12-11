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
`--optimization=remove-bounds-checks` pass proved inside: by a loop over the
list's own length whose body cannot change that length (`basic`), or by a
certificate of the solver that its checker accepted (`aggressive`) -
[ADR-prover-checks-v1](../../../docs/specification/adr/adr-prover-checks-v1.md). The argument for each
call is the proof; this crate holds the one operation the proof licenses.

Beside each operation, `checked::NAME` is its safe twin, with the same
arguments and no `unsafe` to call: it tests the claim the operation's
`# Safety` states and then does it. The compiler writes it at
`remove-bounds-checks:off` and `remove-overflow-checks:off` where the walk
proved a check (ADR-prover-checks-v1 D14); a claim that does not hold stops
the program with `the compiler proved this {what} and it does not hold:
{values} (a defect of the compiler, not of the program)`.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `read` | `get_unchecked` | the caller guarantees `at < items.len()`; a debug build asserts it |
| `cut` | `get_unchecked(start..end)` | the caller guarantees `start <= end <= items.len()`; a debug build asserts it |
| `text_cut`, `text_from` | `str::get_unchecked` | the caller guarantees both ends are boundaries of the text, `start <= end` (the compiler followed each position to that text, unchanged since it was taken, ADR-text-positions-v3 D8, D9); a debug build asserts it with `is_char_boundary` |
| `array` | a `&[T; N]` cast from the pointer at `at` | the caller guarantees `at + N <= items.len()`, and `[T; N]` is `N` consecutive `T`; a debug build asserts it |
| `slot` | `get_unchecked_mut` | the same guarantee, through `&mut` |
| `Whole::unchecked`, through `add`, `sub`, `mul` | `unchecked_add`, `unchecked_sub`, `unchecked_mul` | the caller guarantees the operation does not overflow its type; a debug build asserts it with `checked_*` |
| `Whole::unchecked_shift`, through `shl`, `shr` | `assert_unchecked(k < BITS)` before `wrapping_shl`, `wrapping_shr` | the caller guarantees the count is below the type's width; a debug build asserts it |
| `Signed::unchecked_negation`, through `neg` | `0.unchecked_sub(a)` | the caller guarantees `a` is not the type's least value, so `0 - a` does not overflow; a debug build asserts it with `checked_neg` |
| `copy` | `copy_nonoverlapping` of `end - start` items to `start` | the caller guarantees `start <= end <= into.len()` and `items.len() == end - start`; `into` is `&mut` and `items` `&`, so they do not overlap; a debug build asserts the bounds |
| `write` | a store through `slot` | `slot`'s guarantee; the old element is dropped by the assignment, as `items[at] = value` drops it |
| `push` | a write at `start().add(len)`, then `set_length(len + 1)` | the caller guarantees `len < room`, so the slot lies inside the allocation (`Room`'s guarantee) and holds no item; the value is written before the length counts it, so the length never runs ahead of what is written and no unwritten slot is ever readable; a debug build asserts the room |
| `extend` | `copy_nonoverlapping` of `more.len()` items to `start().add(len)`, then `set_length(len + more.len())` | the caller guarantees `more.len() <= room - len`; `items` is `&mut` and `more` `&`, so they do not overlap; `T: Copy` drops nothing; the items are written before the length grows by exactly their count, so nothing is filled ahead and no unwritten slot is ever readable; a debug build asserts the room |
| `checked::push`, `checked::extend` | `push`, `extend` | the room is tested right before (`len < room`, `more.len() <= room - len`), which is the guarantee the two ask; every other twin is safe code |
| `unsafe trait Room`, `impl Room for Vec` | `set_len` | each method is `Vec`'s own, so `Vec` meets the trait's guarantee; another list type (`task-block`'s `List`) implements it where its own `unsafe` is argued |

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
