# joined-borrow

A task's body with the lifetime of what it borrows erased, where the caller
has proved that the borrow ends where the task is waited for: at its join, or
at the end of the block that holds it. No dependencies, `no_std` with `alloc`.

```rust
let mut items = vec![1, 2, 3];
let read = &items;
// SAFETY: the task is dropped before `items` changes.
let body = unsafe { joined_borrow::erase(move || async move { read.len() }) };
let task = body();
drop(task);
items.push(4);
```

The caller is the code the Nikaia compiler generates, at the start of a bound
task of `async e` whose rest a cell of its block keeps (`nikaia_std::task::Rest`,
Part I 8.2). Safe Rust cannot end a borrow at a point known only at run time:
the cell may still hold the task at the block's end, so `Rest<'b>` and the
gate's `Waiting<'x>` named the borrow's lifetime up to there, and a main-line
write after the task's join was rustc's error although the task was gone
(#3032). The proof is the checker's D8 window
([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D8, NK2104):
no main-line change or move of a binding the task names while the task can
run, that is until the statement where its value is read or the group's end.
This crate holds the one operation that proof licenses
([ADR-218](../../../docs/specification/adr/adr-218.md) D1, D4).

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `erase` | a `transmute` of `Box<dyn FnOnce() -> Pin<Box<dyn Future + 'b>> + 'b>` to the same type with `'static` bounds | the two are the same box of the same trait object, and a vtable does not depend on lifetimes (`std::thread::Builder::spawn_unchecked` erases a closure's lifetime the same way). The caller guarantees that the body and its future are dropped before anything they borrow is changed, moved or dropped: the generated code declares the task's cell after every binding the task names, so the cell is dropped first; `nikaia-std` drops the task at its join (`ChildHandle::join` empties the cell), at the cell's drain (`Rest::finish`), or with the cell where the block is left early; and the checker refuses every main-line change or move of a binding the task names before that join (ADR-async-v7 D8) |
| `erase_sent` | a `transmute` of `Box<dyn FnOnce() -> R + Send + 'b>` to the same type with a `'static` bound | the same box of the same trait object, a vtable does not depend on lifetimes. The caller guarantees the body has ended or been dropped before anything it borrows is changed, moved or dropped: the generated code hands it at once to `nikaia_std::task::on_pool_lent`, whose handle blocks in its `Drop` until the body on the pool has returned (its value read, or the stretch left by a crash or a cancel); the handle lives in the task's group, which ends before the bindings the task names; and the checker refuses every main-line change or move of a binding the task names before the join (ADR-async-v7 D8, D20, #3042) |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

The tests borrow a local, mutably and not, erase the body, and change the
local after the task ended, after it was dropped pending at its pause, and
after an uncalled body was dropped: Miri sees each borrow end before the
change. `scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
