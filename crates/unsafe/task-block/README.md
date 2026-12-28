# task-block

A task's memory block ([ADR-327](../../../docs/specification/adr/adr-327.md)
D4, D5, D10, D12, D15, D18; #490 step 3): a chain of segments up to the task's
budget, each 16 pages of 4 KiB counting what it holds, and the lists and text whose growth the block may refuse. One
dependency, `allocator-api2` (`Vec<T, A>` on stable Rust); the features
`collect`, `tether` and `rayon` add the traits of `winnow-grammar`, `tether`
and `rayon` that `nikaia-std` asks of a list or a text.

```rust
use task_block::{enter, list, place, push, Block, List};

let block = Block::default();       // a task's, taken when it first allocates
let _in = enter(&block);            // in place while the task is polled
let mut xs: List<i64> = list(place::Block);
push(&mut xs, 7);                   // a full block ends the task, here
```

* **A place is known while building** (D19): `place::Block`, the running
  task's block (outside where no task runs), `place::Outside`, `std`'s global
  allocator, or `place::Turn`; each a type of no size implementing `Place`,
  handed to the operation that allocates (`list(place::Block)`,
  `push_in(x, place::Block)`), never kept in the collection. Where the build
  cannot tell, the address answers (`Where`): a list or text keeps the
  allocator `Address`, of no size, whose free and growth ask the address;
  an empty one placed in the block or the turn points at its place's mark,
  so its first growth goes there. Where a value is freed is decided by its
  address: inside the running task's block it goes back to the block,
  anywhere else to the global allocator.
* **`place::Turn` is a loop turn's region** (D18): a bump region of 16 KiB
  (four pages, taken at the task's first turn and held with its block);
  `Turn::start()` (or `turn_mark()`) marks it where a turn begins, and its
  drop (`turn_reset`) goes back to the mark on every way out of the turn. A
  cut is never freed one by one: its free does nothing, the reset gives back
  the turn's bytes whole. A full region takes a chunk of whole segments,
  within the budget, given back by the reset past it. Where no turn is open
  a turn cut goes to the pages, outside where no task runs.
* **A turn has up to four regions** (D21, *Lives that cross take separate
  regions*): 0 is its own, 1 to 3 hold one chunk or more once cut into.
  `region(k)` makes `k` the one cuts go to until its guard is dropped, by
  swapping the block's `turn_*` fields with `k`'s parked ones, so a cut reads
  nothing about regions; `region_reset(k)` empties `k`. `Lives::start()`
  opens the part of a turn that uses them: its drop empties what was taken
  since, on every way out, and what an outer one took is out of its reach.
  Where `k` cannot be had (an outer `Lives` holds it, or the budget has no
  room for its first chunk) cuts stay where they went, and the turn's end
  gives them back. Budget and tally count every region.
* **A full block refuses** (`AllocError`); `push`, `reserve` and `extend` end
  the task in the cold `full`, outside the allocator (D6). A plain
  `Vec::push` on a refusal would abort the process, so every growth goes
  through `try_reserve`.
* **`extend` copies a run with one `copy_nonoverlapping`**, where
  `allocator-api2`'s `extend_from_slice` clones one element at a time.
* **`Text` is valid UTF-8 in a `List<u8>`**, handed out as a `str` without
  being checked again: it only grows by whole `str`s.
* **`List` and `Text` are the ground of Nikaia's `List` and `String`** (D4):
  a newtype, since the orphan rule allows no `FromIterator` on
  `allocator-api2`'s `Vec`; `.collect()`, `Clone` and `Default` build
  outside (D9), `from_iter_in`, `clone_in` and `new_in` where told; hashes,
  order and printing are the slice's and the `str`'s, so a map keyed by them
  keeps `Vec`'s and `String`'s order. `text::{to_uppercase, to_lowercase,
  replace, replacen, repeat, join, format}` build the allocating text
  methods' result where the handle says, with no `String` between; `format`
  writes up to 128 bytes on the stack first (`Formatted`), so its text is one
  allocation of the exact size, and `format_sized` reserves what the caller
  worked out ahead.
* **Toward Rust they cross as they are** (D8): `From`/`Into` between `List`
  and `Vec`, `Text` and `String` hand over the same memory where it is
  outside the running task's block; only a value in the block is copied
  out.
* **`Housed<T>` is a shared value's block** (D5, D6): a value with a block of
  its own, put in place by `inside` for a door, its construction and its
  rebuild, and around its drop. What a door places is the value's, not the
  task's; a full one ends the door in `full`, which the lock reads as a
  poison. What leaves the door is built outside (`Clone`, D9).
* **A block value never leaves its task** (D9): the caller places in the
  block only what cannot outlive the task, and frees it while the task is
  polled. The caller is `nikaia-std` (`src/task.rs` puts a task's block in
  place around each poll and around the drop of its body).

* **`Classes` is the program's allocator under `Counting`** (#3298): blocks
  of up to 1 KiB from size classes (8 to 64 bytes in steps of 8, then four a
  doubling), each from a page of 64 KiB aligned to its size that holds one
  class and its own free list; a free from another thread goes onto the
  page's atomic list, which the owner takes back when its own runs out. An
  emptied page goes to a pool for any thread and class; pages are mapped
  4 MiB at a time and kept. A block's segments come from the same pool and go
  back to it (ADR-327 D20). A thread's heap is left at its end for the next
  thread. Larger blocks, and alignments past 64, are `System`'s.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `impl Send for Block` | a block's raw pointer crosses threads with its task | the block's memory is reached only through `CURRENT`, while the task that owns the block is polled; between polls nothing points into it |
| `Block::take`, `take_slow`, `run` | `start.add(at)` | `at + size` is checked to lie inside the page, or the run's pages are free and inside the block's `BLOCK` bytes |
| `segment_taken`, `segment_given` (`classes.rs`, from `segment`, `hand_back`, `Drop for Spares`) | a page of the pool as a block's segment, its header written again when it comes back | a page and a segment are 64 KiB aligned to their size (asserted while building); a page taken from the pool is on no list and no heap's, so the block alone reaches it, and the header is written before the page is pushed; under `cfg(kani)` both are `System`'s, with `MEMORY`'s layout |
| `Block::next`, `whole`, `chained`, `in_chain`, `give_if_chained`, `give_chained`, `deciding`, `settle`, `decide`, `budget_running`, `budget_of_running` | the block's `chain` (`UnsafeCell`) as `&mut` or `&` | a block is reached only by the one thread that polls its task (`CURRENT`); each borrow ends inside the function, before `take` is called again, and no other borrow of the chain lives meanwhile |
| `Block::whole` | `System.alloc(run_layout(n))` | the layout has a non-zero size; a null answer is a refusal |
| `Block::give_chained`, `Drop for Block` | `System.dealloc(start, run_layout(n))` | a run is kept with the count it was allocated with, and is given back once: by its one allocation's free, or with the block |
| `Block::grow` | `copy_nonoverlapping(ptr, moved, old)` | both are live cuts of at least `old` bytes, and two live cuts never share a byte: a cut's bytes return to a page only when its count frees the page |
| `hand_back` (from `Drop for Block`, `give_chained`), `Drop for Spares` | `segment_given(memory)` | `memory` came from `segment_taken` and nothing points into it any more: the task is over (its `Entered` is gone), its segment holds nothing (every page's count is nothing), or it is a spare |
| `impl GlobalAlloc for Counting` | the global allocator's contract, every call `Classes`' | each call hands the caller's arguments to `Classes` unchanged and returns its answer; the count touches only the `outside` `Cell` of the block in place (`current`), never memory, and allocates nothing. A block's own segments come from `System`, not through it, so a segment is never counted as held outside |
| `impl GlobalAlloc for Classes` (`classes.rs`) | the global allocator's contract | a layout of up to 1 KiB and an alignment of at most 64 has a class (`class`), a pure function of the layout, so `dealloc` and `realloc` reach the class `alloc` used: a block of a class goes back to its page, any other layout to `System`, unchanged. A same-class `realloc` keeps the block, which holds the class's size; any other copies `min(old, new)` bytes into a new block and frees the old one |
| `take`, `from_page`, `refill` | a page's header and free list through raw pointers | a page on a heap's lists is that heap's, and a heap is reached through `HEAP` only by the one thread it is set for (or the late heap under `LATE`); a block on a free list, or carved at `carved`, lies in its page after the header, is no live block's, and holds a `Free` while free |
| `give` | the page header at `block & !(PAGE - 1)`, by the chunk's provenance `empty_page` exposed | pages are aligned to `PAGE` and a block of a class lies inside one past its header; the header was written before the page's first block was handed out, and a page is never given back to the system; the block's own provenance covers only the bytes asked for once a `Box` or a `Vec` held it, so the header, and the free list's link written into the block, are reached through the chunk's (ADR-pointers-v1 D11) |
| `given_by_other` | a push onto the page's `remote`, and the owner's `pending` | only the atomic fields are touched; the owner is read before the push, the block keeps the page's count above nothing until the owner takes the list back, so the page stays its owner's meanwhile, and a heap is never freed |
| `given_back`, `reopen`, `push`, `second`, `unlink` | a page's links and its place on the lists | the page and both lists are the calling thread's heap's; a page goes to the pool only with no block out, so no free can reach it there |
| `Locked::with`, `Shared`, `Owner::drop`, `adopt`, `empty_page`, `pooled` | the pool of pages and of left heaps | `busy` admits one thread at a time; a page of the pool and a left heap are no thread's |
| `new_heap`, `empty_page` | `System.alloc` of a heap, `write` of a heap or a page header | fresh memory of the layout written once before it is read; a chunk's pages lie inside the `CHUNK * PAGE` bytes mapped |
| `platform::map` | `mmap`/`munmap`, `VirtualAlloc` (ADR-platform-layer-v1) | an anonymous private mapping touches no existing memory; the runs unmapped before and after the aligned run lie in the mapping just made and nothing points into them |
| `current` | `CURRENT`'s pointer as `&Block` | it is set only by `enter` from a live `&Block` and reset when that `Entered` is dropped, which the block's owner holds for the poll |
| `Drop for Housed` | `ManuallyDrop::drop(&mut self.value)` | the value is dropped once, in the `Housed`'s own drop, with its block in place, and nothing reads it after; the block is dropped after it, as a field |
| `answered` | `NonNull::new_unchecked` | a block's cut is `start.add(at)` of a non-null `start` |
| `impl Allocator for Where` (and `place::Block`, `place::Turn`, `Address`, which hand on to it) | the allocator's contract | a block cut stays valid until it is given back or the task ends, and no block cut outlives its task (D9); a pointer not inside the running block is the global allocator's, which answers for it |
| `Where::deallocate`, `give_back`, `give_back_elsewhere`, `grow` | `Global.deallocate`, `Global.grow` | reached only for a pointer not in the running task's block, so one `Global` allocated; the caller keeps the contract's layout. The quick test reads `QUICK`, a copy of the block in place's turn space and filter that `enter`, `outside`, `Entered`'s drop and `refilter` write on every change of either, so it rules out only what the block itself would (#4060) |
| `List::extend_copied` (`extend`) | `copy_nonoverlapping` into spare capacity, `set_len` | `reserve` left room for the run, `T: Copy` has nothing to drop, and a list and the run it is extended from are two values |
| `unsafe impl proven_index::Room for List` | `Vec::set_len` through `set_length` | each method is the held `Vec`'s own, so the list meets `Room`'s guarantee as `Vec` does; `proven_index::push` and `extend` append into the room the compiler proved (ADR-prover-checks-v2 D13) |
| `Where::allocate_zeroed` | `write_bytes(0)` over a block cut | the cut was just taken for `layout.size()` bytes and is live; outside, `Global.allocate_zeroed` is the global allocator's `alloc_zeroed` (`Counting`, then `Classes`: calloc for a large block, #3317) |
| `unsafe impl Zeroed` for the whole numbers, `f32`, `f64`, `bool`, arrays and tuples of them | all-zero bytes are a value | every bit pattern of a whole number is one, all-zero floats are `0.0`, the zero byte is `false`; an array or tuple is its parts, and padding holds no value |
| `List::zeroed_unchecked_in` (from `zeroed_in`, `zeroed_list!`) | `Vec::from_raw_parts_in` over `allocate_zeroed(Layout::array::<T>(n))`, or `set_len(n)` with no bytes | `place` allocated exactly `n` elements' layout, every byte zero, and the `Vec`'s `Address` frees it by its address; the caller vouches all-zero is a `T`: `zeroed_in` by `T: Zeroed`, `zeroed_list!` by a pattern that names every field of the struct (no `..`, so rustc refuses one left out) and asks each to be `Zeroed`. A `T` without size or `n` of 0 needs no bytes |
| `List::set_len` | `Vec::set_len` | an `unsafe fn` with `Vec::set_len`'s contract, handed to its caller |
| `From<Vec<T>> for List<T>` | `Vec::from_raw_parts_in(.., Address)` | `std`'s `Vec` allocated with the global allocator (or not at all, for no room or a zero-sized `T`, which both `Vec`s treat alike); `Address` frees a pointer outside every block with the same allocator, and the `std` `Vec` is never dropped |
| `From<List<T>> for Vec<T>` | `Vec::from_raw_parts`, or a move out of the block | outside the running block (`is_outside`) the memory is the global allocator's, which `std`'s `Vec` frees; a block list's elements are moved with `copy_nonoverlapping` into a new `Vec` with room for them, and the block list is rebuilt with length 0, so it frees only its memory |
| `Text::as_str`, `as_mut_str` | `str::from_utf8_unchecked` | every append is a whole `str` (or a `char` encoded as one), and `make_ascii_lowercase` changes only ASCII bytes; a `&mut str` can only be changed into UTF-8, and `insert_str`, `remove`, `truncate`, `pop` and `split_off` cut only at character boundaries |
| `From<Text> for String` | `String::from_utf8_unchecked` | the bytes are the text's, UTF-8 |
| `Text::bytes_of` | `&T` → `&Text` | the cast is made only where `T`'s `TypeId` is `Text`'s (`text_key::same`), and `Text` has no lifetime parameter, so equal ids mean the same type; a thin pointer cast keeps the address. The std map hashes a key's bytes through it, the same bytes a query of text is hashed by |
| `Formatted` (`text::format`, a text only read) | `ptr::copy_nonoverlapping` into, and `slice::from_raw_parts` and `str::from_utf8_unchecked` over, the first `len` bytes of a `[MaybeUninit<u8>; 128]` | `write_str` copies a whole `str` only where `128 - len` holds it, from a borrow that cannot lie in the array lent `mut`, and raises `len` by its length: the first `len` bytes are always written and whole `str`s. A longer text goes to a `Text`, and the array is not read again |
| `impl Send`, `Sync for Boxed<T>` | a box's raw pointer crosses threads | a `Boxed<T>` owns its `T` alone, as a `Box<T>` does; a placed box crosses to no other task (D9), an outside one is the global allocator's, which any thread frees; a shared box hands out only `&T` |
| `Boxed::at` | `ptr.write(value)` | fresh memory with `T`'s layout from the place's `allocate`, written once |
| `Boxed::into_inner`, `Drop for Boxed` | `ptr.read()` or `drop_in_place`, then `free` | the value was written at construction; it is read or dropped once (`into_inner` takes the box into `ManuallyDrop`), and the memory freed once after |
| `free` (from `Boxed`) | `Where::Turn.deallocate` | it frees by the address (D16): a cut of the turn region goes with its turn (D18), a cut of the running block goes back to it, any other pointer to the global allocator, which allocated it; a placed box is freed while its task is polled (D9) |
| `Block::bump` | `base.add(at)` | `at + size` is checked against `turn_end`, the length of the space `turn_base` starts: the region's own four pages (a run of the block's) or a chunk of whole segments, both live while a turn is open; a switch of region swaps the two together (D21) |
| `Block::chunk` | `System.alloc(run_layout(n))` for a chunk of more than a segment; the chain's `extra`, the block's `chunks` and `turn_numbered` (`UnsafeCell`) as `&mut` | the layout has a non-zero size and a null answer is a refusal; the cells are reached only by the thread that polls the task, each borrow ending before anything reaches the block again |
| `Block::in_chunk`, `turn_reset`, `give_chunks` | the block's `chunks`, `turn_numbered` and `chain` as `&` or `&mut` | as `Block::chunk`; `give_chunk` touches neither |
| `Block::regions_made` | `System.alloc(REGIONS_LAYOUT)`, `write` | the layout has a size, a null answer is handed on as "no region", and the memory is written whole before it is read (D21) |
| `Block::region_to`, `region`, `regions_reset`, `parked_chunks`, `Lives::start` and its `Drop` | the block's `Regions` and `chunks` as `&` or `&mut` | null is asked first; the `Regions` are the block's own, reached only by the thread that polls the task, and each borrow ends before anything reaches the block again; `region_to` moves a region's fields whole, so `turn_base` and `turn_end` always belong together, and a region is emptied only while cuts do not go to it and no outer `Lives` holds it (D21) |
| `Drop for Block` of the `Regions` | `drop_in_place`, `System.dealloc(.., REGIONS_LAYOUT)` | allocated with that layout by `regions_made` and freed once, with the block, after the parked chunks are given back |
| `give_chunk` (from `give_chunks`, `Drop for Block`) | `System.dealloc(start, run_layout(n))` | a chunk of more than a segment was allocated with that layout and is given back once: by the reset of the turn that took it, or with the block; a chunk of one segment goes back through `hand_back` |
| `Where::grow` (a turn cut) | `copy_nonoverlapping(ptr, moved, old)` | a cut grows in place only where it is the last of the open turn (`Block::turn_grow`); any other is copied to a fresh cut of the pages (`Where::Block`), so an inner turn's reset never takes back an outer cut's growth: both are live cuts of at least `old` bytes, and the old cut is not reused before its turn ends |
| `Where::deallocate` of a turn cut | nothing is freed | a cut of the turn region (`in_turn`: its own space or a chunk of an open turn, in any of its regions) goes back whole with its turn (ADR-327 D18) or its region (D21); the compiler places in `place::Turn` only what ends with the turn, so nothing reads it after the reset |
| `empty_at` (`List::new_in`, `Text::new_in`, `split_off`), `grow_exact_at`, `List::try_reserve` of a marked list | `Vec::from_raw_parts_in(mark, 0, 0, Address)`, or the parts of a new `Vec` written over a marked one | a `Vec` with no room allocates nothing and frees nothing, so its pointer only has to be non-null and aligned: a mark is a page-aligned static, given only to a `T` with a size and aligned to a page at most (else the pointer dangles); a marked `Vec` has no elements, so writing a new empty buffer over it drops nothing (D19) |
| `Where::mark` | `NonNull::new_unchecked` over a static's address | a static's address is never null |
| `Deref`, `DerefMut for Boxed` | `NonNull::as_ref`, `as_mut` | a live box holds a written value, and the borrow is the box's |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

The tests run the block's paths under both of Miri's aliasing models: a list
outside any task, a cut in the block and one outside, a megabyte allocated a
kilobyte at a time under the 64 KiB block (D10), runs of pages given back, a
full block that refuses and a freed one that takes again, growth in place and
by a move, segments chained up to a budget and a run of all 16 pages in a
fresh one (D15), a task polled inside another, a block reused by the next task, an
alignment past a page, text, and a box (D16): one pointer wide, a placed
tree in the block and given back, an outside box freed outside inside a task,
a clone outside, a box taken apart, and a full block ending the task.

They run a turn's region too (D18): cuts in its space and in chunks past it,
one longer than a segment, given back at the turn's end and by a panic, growth
in place and by a move, and a mark inside a turn. And the regions beside
it (D21): one emptied and used again while another's values are read, a value
freed by its address, the cases where no region is given, nested `Lives`, and a
block dropped while its regions hold chunks.
