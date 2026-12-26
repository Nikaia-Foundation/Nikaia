# What a `par_iter` chain costs against Rayon

[ADR-async-v7](../../docs/specification/adr/adr-async-v7.md) D28 accepts the
lowering of a `par_iter` chain only with measured rows:
`par_iter().map(…).collect()` over 10^6 elements counted against Rayon, once
with a lambda that can throw and once with one that allocates (#988 item 11,
#2502).

Each row is a `.nika` program and its Rayon twin, the same steps on both
sides: the list `0..<n` made first, the chain, the result summed (its
values, or its texts' lengths) and printed. In the row that can throw no
element fails, so both sides do the same work; Rayon's `collect` into a
`Result` keeps one failure and Nikaia's walk keeps every one (D26), which is
what that row costs.

| row | Nikaia | Rayon |
|---|---|---|
| allocates | `allocates.nika`: `xs.par_iter().map(fn(x) { f"{x}" }).collect()` | `src/bin/par_map_allocates.rs`: `xs.par_iter().map(\|x\| format!("{}", x)).collect()` |
| can throw | `throws.nika`: `xs.par_iter().map(fn(x) { work(x) }).collect()`, `work` throwing `Bad` for a negative element | `src/bin/par_map_throws.rs`: `xs.par_iter().map(\|x\| work(*x)).collect::<Result<_, _>>()` |

```sh
nikaia run benches/par-map/par_map.nika                  # 10^6 elements, 4 threads
nikaia run benches/par-map/par_map.nika -- 10000 2       # quicker
NIKAIA=$PWD/target/fast/nikaia nikaia run benches/par-map/par_map.nika
```

`par_map.nika` builds both sides at opt-level 3, 16 codegen units, **no LTO**,
no debug info, glibc linked statically: the Rayon side with the workspace's
`release` profile and `-C target-feature=+crt-static`, the
Nikaia side through its `[build.x86_64-linux]`, one build (the script stops
unless the emitted Rust walks through `nikaia_std::par::`). The Nikaia package keeps its overflow
checks, as every Nikaia build does. Both run on Rayon's global pool, pinned by
`RAYON_NUM_THREADS`; the Nikaia side with `io-method = "blocking"`
(`docs/measuring.md`). It checks that both print the same bytes, then counts
each with callgrind (`--branch-sim=yes`): total instructions, and mispredicted
branches, conditional and indirect.

## The table

2026-12-22, commit `10d49ea8e3`, valgrind 3.22.0, rustc 1.100.1, 4 threads,
10^6 elements, both sides linked statically with glibc and printing the same
bytes (`1000000 1499999500000` and `1000000 5888890`):

| lambda | Nikaia: instructions | mispredicted | Rayon: instructions | mispredicted |
|---|--:|--:|--:|--:|
| can throw | 178,653,782 | 7,994 | 44,658,311 | 11,449 |
| allocates | 600,831,444 | 14,767 | 774,256,919 | 15,191 |
| (0 elements: start and end) | 294,326 | 5,789 | 277,746 | 5,410 |

**Of the Nikaia side, 127 M in each row is the output's order, not the
chain**: after each call of the lambda the walk empties what its thread
printed (`nikaia_std::io::out_point`, [ADR-output-buffering-v1](../../docs/specification/adr/adr-output-buffering-v1.md)
D3.6), 127 instructions an element, where these lambdas print nothing.

**The chain whose lambda can throw counts 4.0 times Rayon's program, 1.16
times without that.** Nikaia collects each element's `Result` into a list on
the pool (23 M), then `nikaia_std::par::kept_failures_listed` reads that list
up to its first failure (6.0 M) and, where none failed, takes the values out
in the list's own buffer, which becomes the result (10.0 M, std's in-place
collect); Rayon's `collect::<Result<_, _>>` writes the values straight into
the result. The sum after the chain keeps its overflow check.

**The chain that allocates costs less than Rayon's**: 22 % fewer
instructions, that emptying included. Both lower onto the same
`rayon::slice::Iter` (`nikaia_std::par::iter`), and both lambda bodies format
the number; Nikaia's text is allocated by its own allocator (`task_block`),
Rayon's by glibc's `malloc`.

Rayon's twin with `x.to_string()` instead of `format!` counts 548,489,831
instructions: the integer's own `to_string` skips `core::fmt::write` and
`pad_integral`, which `f"{x}"` reaches through `format!`. That is the
f-string's lowering, not the chain's, so the row compares the same body.
