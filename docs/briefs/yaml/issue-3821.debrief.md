1. **Most time:** measuring yaml events "through `benches/yaml/bench.nika`". The full bench builds every Rust YAML library, so I rebuilt its build and input by hand: the events project, a HEAD `NIKAIA_SYSROOT` copy and the `scalars` generator. After that came a test filter (`list|text`) that matched 1,478 tests, which I had to kill.
2. **Looked up:** how `Address` and `Where` free memory (`lib.rs`, near line 1855), and which `Vec` methods `list.rs` and `text.rs` call. Also which list methods Nikaia has: `split_off`, `append` and ranged `drain` are missing, and `String` has no `truncate`.
3. **Checks run:** a scratch Rust callgrind bench (decisive), an asm and per-function callgrind diff (found the free regression), `task-block` test, clippy and Miri under both models, the yaml events A/B, program tests by filter, and pre-push. Wasted: the first background run with broad filters, and one bench rerun after moving the free out of line, which changed nothing alone.
4. **One change:** builder.md should say how to count one program and one input of `benches/yaml` without the whole bench, or bench.nika should get a `--only events:scalars` flag.
5. **What the issue lacked:**
   - `broke I5`: the issue's figures come from a Rust program it does not show; the bench source was missing, so I wrote my own, and its absolute figures differ from the table's.
   - `rules-gap`: the issue does not name the input size of the yaml figure (1 MB or 10 MB).
   - `knowledge: Measuring | yaml events on scalars counts 89.11 M at 10 MB and 9.77 M at 1 MB on HEAD 885bfc696 (2026-12-14).`
6. Traps for the next builder:
   - `Fact: Core | `join` on PATH here is a bench binary (benches/overlap), not coreutils' join; compare callgrind function lists with diff.`
   - `Fact: Core | A `nikaia test --filter` on a common word (list, text, vec) matches over 1,400 program tests, most of the suite; count with `ls tests/compiler/tests | grep -c WORD` first.`
   - `Fact: Measuring | Freeing through `Address` inlined into a `Drop` costs 2 instructions per free (the global free checks size != 0 again); an out-of-line free with `assert_unchecked(size != 0)` avoids it.`
7. For the next builder in this area:
   - `Fact: Measuring | List/Text buffer: crates/unsafe/task-block/src/placed.rs (len-first PlacedVec, fa3d2d168); rare operations go through allocator-api2's Vec via `with_api`.`
   - `Fact: Measuring | The Rust escape loop (2 M characters into &mut Text, opt 3, LTO, cu 1) counts 47.89 M at 885bfc696 and 41.95 M at fa3d2d168 (2026-12-14); yaml events on scalars at 10 MB: 89.11 M, then 86.77 M.`

One more thing: after my commit, `placed.rs` changed on disk. I did not make that change; it may be another agent's, and the supervisor should check it.
