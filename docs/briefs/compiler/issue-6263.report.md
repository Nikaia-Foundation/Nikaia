Result: done
Tests: `nikaia test --std --filter parser` 82 passed, 0 failed; `the_parser_runtimes_room_is_no_programs_to_name`, `a_struct_holding_a_handle_has_no_clone` and `a_struct_holding_a_connection_builds` passed with `--both-settings`; `scripts/check-unsafe-crates.sh crates/unsafe/kept-room` rc 0; `cargo clippy --all-targets -- -D warnings` clean; full suite not run
Gate: green, but only on a second run of `expectations`: the first full pre-push was red there (1580 passed, 1 failed, a missing shared library in the cache), the failed test then passed alone and `--only expectations` was green (1577 tests); all other checks were green or skipped in the first run
Deviation: `mem::Room` added to `COMPARE_UNCOPIED` in `check_compare.nika`, outside the issue's limits, since `Spare` otherwise derived a `Clone` that does not build; `take` gives the room only at exactly equal item size and alignment, since a `Vec` frees with its own items' layout; the thread's place is one exchange plus a mark, so a program that parses once registers no destructor; `KeptSpare` lends its `Spare` as the public field `spare`, since Nikaia has no Deref; Rust added under ADR-platform-layer-v1 (#557, #125): `crates/unsafe/kept-room`, and `Room`, `thread_is_marked`, `mark_thread` in `crates/nikaia-std/src/mem.rs`
Found: `struct H { f: net::Stream }` passed to a function does not build: NK1343, "the trait bound `nikaia_std::net::Stream: Clone` is not satisfied"; the type is missing in `COMPARE_UNCOPIED`
Found: a struct holding an `fs::Writer`, passed to a function, does not build: NK1343, "`Buffered` doesn't implement `Debug`"
Found: `fn put[T](mut self, keep items: Vec[T]) sync { let held: Vec[T] = items; self.n = held.len() }` gives NK1334 ("never keeps it") and then NK1343, "Expected `List<T>` found reference `&[T]`"
Found: `spare.put([1, 2, 3])` with `put[T](keep list: Vec[T])` lowers to `vec![1, 2, 3]`, whose items Rust makes `i32` instead of `i64`; the test showed "held is 16" where at least 24 was expected
Found: pre-push `expectations` failed once in `a_negative_reserve_stops_the_program`: "error while loading shared libraries: libnikaia_run_plain_bundle_d2b397d24a2a7513.so: cannot open shared object file: No such file or directory"; the driver's suite ran at the same time, a race on the shared cache is suspected and not confirmed
Needs: none
Changelog: none
Issue: rules-gap, its limits left out `crates/nikaia-compiler/src/check_compare.nika`, which any new `std` handle without `Clone` needs once a struct holds it; I did not look up which I-rule covers this
Owner: none
Comment: #5902, the names to call are `Spare::kept()`, whose `KeptSpare` lends its room as the field `spare`, `Sink::from_spare(spare)` and `sink.recycle(spare)`; the room passes on only between items of equal size and alignment, and a function that drops a `KeptSpare` touches everything (ADR-touch-kinds-v2 D6)
Friction: pre-push with a compiler or `std` change staged ran past the 10-minute foreground limit, was killed and had to be started again
Pushed: local 4dedd04da53b94d2708e0b6d1c65656349c9f4a6
Commit: Parser runtime: `Spare` and `KeptSpare` keep the room of an emptied list (Fixes #6263)
Files: crates/unsafe/kept-room/Cargo.lock crates/unsafe/kept-room/Cargo.toml crates/unsafe/kept-room/README.md crates/unsafe/kept-room/src/lib.rs crates/unsafe/kept-room/tests/room.rs docs/specification/adr/adr-218.md Cargo.lock crates/nikaia-compiler/src/check_compare.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_compare.rs crates/nikaia-std/Cargo.toml crates/nikaia-std/src/mem.rs crates/nikaia-std/std.contracts tests/compiler/tests/the_parser_runtimes_room_is_no_programs_to_name.nika tests/compiler/tests/the_parser_runtimes_room_is_no_programs_to_name.stderr packages/parser-generator/runtime/context.nika packages/parser-generator/runtime/lowered.rs packages/parser-generator/runtime/lowered/context.rs
Fixes: #6263

> "The room of an emptied list given to a list of another item type, and kept for a thread" (#6263) is finished. It is in three local commits, not pushed: `e29a1735`, `10709a26` and `4dedd04d`, the last with `Fixes #6263`.
> 
> ## What works now
> - **The list's room:** `crates/unsafe/kept-room` holds the memory of an emptied list without its item type. It has a README, Miri tests and its row in ADR-218 D4.
> - **Private to `std`:** `std.contracts` declares `mem::Room`, `mem::thread_is_marked` and `mem::mark_thread` for the parser runtime only. A program that names one gets NK1110.
> - **The parser runtime:** `context.nika` has `Spare`, `KeptSpare` with its `Drop`, `Sink.from_spare` and `Sink.recycle`. The decisions are in Nikaia:
>   - Rooms above 64 KiB are freed.
>   - The larger of two rooms stays.
>   - A thread's first parse keeps none.
> - **The old note:** the header bullet saying the language can't express this is gone.
> 
> ## How I checked it
> - `nikaia test --std --filter parser`: 82 passed. The new tests cover:
>   - 100 sinks over 100 texts, which ask for no memory after the first
>   - the 64 KiB limit
>   - a parse inside a parse, with either one larger
>   - items of another size
> - `scripts/check-unsafe-crates.sh crates/unsafe/kept-room` and clippy are green, and a second `lower-std` changed nothing.
> - The new compiler test and the two existing tests on structs holding handles pass in both settings.
> - **Pre-push needed a second run:** in the first, `a_negative_reserve_stops_the_program` failed because `libnikaia_run_plain_bundle_….so` was missing. The test passed alone, and rerunning that gate (1577 tests) was green. The driver's suite was running at the same time, so I suspect a race on the shared cache, but I did not confirm it.
> 
> ## Built otherwise than the issue says
> - **Exact fit only:** `take` hands the room over only when item size and alignment are exactly equal, because a `Vec` frees its memory with its own items' layout. Otherwise the list starts empty and the room stays.
> - **Thread storage:** this is one exchange plus a mark per thread. A program that parses once never sets up the place that needs cleaning at thread end.
> - **`KeptSpare` lends its `Spare` as the public field `spare`.** The code generator work in #5902 has to use that. A function that drops a `KeptSpare` also counts as touching everything (ADR-touch-kinds-v2 D6).
> - **One compiler change outside the issue's limits:** `mem::Room` joined the list of handles without `.clone()` in `check_compare.nika`. Without it `Spare` did not build.
> 
> ## Rust added (for #557 / #125, under ADR-platform-layer-v1)
> - the crate `kept-room`
> - `Room`, `thread_is_marked` and `mark_thread` in `crates/nikaia-std/src/mem.rs`
> 
> ## Left for the driver
> I did not touch the tracked `nikaia.lock` files. Those listing `std`'s crates, such as `sum-blocks`, will probably need `kept-room` when the driver regenerates them.
> 
> ## Also broken, not fixed
> - **A struct holding a `net::Stream` does not build:** `struct H { f: net::Stream }`, passed to a function, gives NK1343, "`Stream: Clone` is not satisfied". The type is missing from the same list in `check_compare.nika`.
> - **A struct holding an `fs::Writer` does not build:** NK1343, "`Buffered` doesn't implement `Debug`".
> - **A `keep` parameter bound by a typed `let` is misjudged:** this gives NK1334 ("never keeps it"), then NK1343, "Expected `List<T>` found reference `&[T]`":
>   ```
>   fn put[T](mut self, keep items: Vec[T]) sync {
>     let held: Vec[T] = items
>     self.n = held.len()
>   }
>   ```
> - **Number literals passed to a generic parameter become `i32`:** `spare.put([1, 2, 3])` with `put[T](keep list: Vec[T])` makes a list of 4-byte numbers instead of `i64`. I saw it only through the memory size; the one value I printed was right.
> 
> The `miri`, `rust-src`, `clippy` and `rustfmt` components were added to the nightly toolchain on this machine, which the Miri check installed.
