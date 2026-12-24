# WebAssembly: Nikaia and Rust beside their native figures

What a program costs in WebAssembly against the same program built natively,
for Nikaia and for Rust (#4750). Two programs, each written as a library, since
`wasm32-unknown` builds libraries only (Part III 15.3):

| program | Nikaia | Rust |
|---|---|---|
| the VCF counter of [`benches/vcf`](../vcf) | [`nikaia/vcf/main.nika`](nikaia/vcf/main.nika): nikaia-vcf's counting, unchanged, fed in chunks | [`rust/vcf`](rust/vcf/lib.rs): `benches/vcf/control.rs`, unchanged, fed in the same chunks, the line ends found with the `memchr` crate |
| binary-trees of [`benches/game`](../game) | [`nikaia/trees/main.nika`](nikaia/trees/main.nika): the game program, a recursive enum; its inner loop's trees are placed in the loop-turn region (ADR-327 D18) | [`rust/trees`](rust/trees/lib.rs): the game's fastest Rust entry, a bumpalo arena a tree, without its threads. [`rust/boxes`](rust/boxes/lib.rs): a `Box` a node, the Nikaia program's own algorithm over the system allocator, as a control |

## The method

`nikaia run benches/wasm/wasm.nika` builds everything, checks that every build
of a program prints the same bytes, counts each run with callgrind
(`--branch-sim=yes`, [docs/measuring.md](../../docs/measuring.md)) and prints
the tables; `--records N` and `--depth N` set the inputs' sizes. It needs
x86-64 Linux, valgrind, a C compiler, Rust's `wasm32-unknown-unknown` target
and, the first time, the network.

* **One host on each side.** Every library has the C interface `nikaia build`
  writes. [`driver.c`](driver.c) feeds it standard input in chunks of 64 KiB
  natively; [`driver.wat`](driver.wat) does the same under wasmtime 52.0.1,
  which the run downloads once and checks against a pinned sha256.
* **The engine's compiler is not counted.** The modules are compiled ahead
  with `wasmtime compile`, for x86-64's baseline, so no figure follows the
  machine's features. Wasmtime's compiler is not a browser's: the ratios
  between the programs carry over better than the counts.
* **The host is subtracted.** [`rust/idle`](rust/idle/lib.rs), a library that
  does nothing, is counted on the same input on each side: the process, the
  engine's start and the reading of the input. The figures below are what is
  left.
* **The builds**: `opt-level = 3`, one codegen unit, no link-time
  optimisation, on both sides and both targets; Nikaia keeps its overflow
  checks. No module uses WebAssembly's SIMD instructions, which neither
  compiler does unless told to.
* Callgrind counts a large `memcpy` as one instruction a byte, more than it
  costs to run.

## The figures

2026-12-23, rustc 1.100.1, valgrind 3.22.0, wasmtime 52.0.1, the compiler of the
commit that lends an entry point its bytes. The host alone, subtracted:
616,967 native and 86,594,179 wasm32 for the VCF input (39 MB read), 603,745
and 4,304,802 for the trees.

The VCF counter, 100,000 records:

| program | native | wasm32 | wasm32 / native | vs. Rust, native | vs. Rust, wasm32 | mispredicted, native | mispredicted, wasm32 |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| nikaia-vcf | 56512948 | 154042332 | 2.73 | 1.21 | 0.74 | 694457 | 812718 |
| rust-vcf | 46584004 | 208630911 | 4.48 | 1.00 | 1.00 | 840869 | 1100932 |

binary-trees, depth 16:

| program | native | wasm32 | wasm32 / native | vs. Rust, native | vs. Rust, wasm32 | mispredicted, native | mispredicted, wasm32 |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| nikaia-trees | 4377102581 | 4303589206 | 0.98 | 6.81 | 3.49 | 8916682 | 12903246 |
| rust-trees | 643100569 | 1233518324 | 1.92 | 1.00 | 1.00 | 7019946 | 12570387 |
| rust-boxes | 3673422891 | 6637861844 | 1.81 | 5.71 | 5.38 | 20697575 | 18611610 |

In neither program does Nikaia lose more than Rust on the way to wasm32.

**The VCF counter.** Most of the difference is the search for line ends.
Natively `memchr` picks AVX2 at run time, and Nikaia's `find_all` works with
the baseline's instructions: 12.2 million instructions against 23.7. In
wasm32 without SIMD both work on words, and the order turns round: 137
million against 95. The counting itself costs 1.8 times its native
instructions for Nikaia and 2.1 times for Rust. These figures are not those of
`benches/vcf`, whose programs read standard input themselves.

**The trees.** A Nikaia library does not use the loop-turn region yet: an
entry point enters no task block, so every node comes from the allocator, on
both targets, where the same trees in a Nikaia program
(`benches/game/binary-trees`, depth 16, whole process) count 812,736,357. To
see what the task block's pages cost in WebAssembly, the generated Rust of
this library was changed by hand once, on 2026-12-23, to enter a block
(`nikaia_std::block::for_a_task`) around `report`, built with the same
settings and counted the same way:

| program | native | wasm32 | wasm32 / native | vs. Rust, native | vs. Rust, wasm32 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| nikaia-trees, in a task block | 897630781 | 1728696784 | 1.93 | 1.40 | 1.40 |

So the pages, which come from the system allocator on wasm32, lose no more
there than Rust's bump arena does.
