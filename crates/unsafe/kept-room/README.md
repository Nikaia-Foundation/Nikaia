# kept-room

The memory of an emptied `Vec`, kept without the type of its items, and given
to a `Vec` of another type whose items have the same size and alignment. A
parser that views a stream window by window fills a list of `&'window str` for
each window; every window is another type, so safe Rust cannot hand the list's
memory on. No dependencies.

```rust
use kept_room::Room;

let mut room = Room::new();
room.put(vec![1_u64, 2, 3]);     // emptied, its memory kept
let list: Vec<i64> = room.take(); // the same memory, no items
assert_eq!((list.len(), list.capacity()), (0, 3));
```

`Room::swap_with_thread` exchanges a room with the one the calling thread
holds, so a room outlives a call; the thread frees it when it ends.
`mark_thread` and `thread_is_marked` are one flag per thread. The crate makes no
choice: how large a room may be to be kept, which of two is kept and from which
call on is the caller's, `Spare` and `KeptSpare` in
`packages/parser-generator/runtime/context.nika`
([ADR-platform-layer-v1](../../../docs/specification/adr/adr-platform-layer-v1.md)).

A room is taken only by a type of **exactly** the size and alignment it was
made for. A smaller item would fit the memory, but a `Vec` frees with the layout
of its own items, and that has to be the layout of the allocation.

## Every `unsafe`, and why it holds

| where | what | why it holds |
| :--- | :--- | :--- |
| `take` | `Vec::from_raw_parts(ptr, 0, capacity)` | `ptr` and `capacity` are those of a `Vec` that `put` took over, whose items had `T`'s size and alignment, so the allocation has the layout a `Vec<T>` of that capacity frees with. The length is 0, so no value of the old type is read as a `T`. The room's capacity is set to 0 before, so the memory has one owner |
| `put` | `NonNull::new_unchecked` | a `Vec`'s pointer is never null |
| `free` | `dealloc(ptr, size * capacity, align)` | the layout the `Vec` allocated with; `put` keeps no list without memory, so the size is not 0, and the product was checked against `isize::MAX` when it was allocated. The capacity is set to 0 before, so it is freed once |
| `Send`, `Sync` | `unsafe impl` | the memory holds no value and is the global allocator's, which frees from any thread; `&Room` reads numbers alone |

The thread's room is a `Cell<Room>` and needs no `unsafe`. On a thread that has
already freed it, `swap_with_thread` does nothing and the caller's room is freed
by its own drop.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test && cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
cargo +nightly miri test --all-features                       # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test --all-features
```

`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
