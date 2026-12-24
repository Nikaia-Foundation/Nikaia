1. The waiting: one cycle (`lower-std`, build, `lower-std`), the 58-test filter run, then clippy with pre-push, whose `expectations` step ran 1099 tests. The code change itself was 12 lines of Nikaia.
2. Where a `comptime` is written as a Rust `const`: `Stmt::Comptime` in `emit_stmt.nika` and `Item::Comptime` in `emit_item.nika`. Also that b23f2b4b05 had already removed the braces warning. No ADR was needed.
3. Checks:
   - Useful: both new tests on `$NIKAIA_OLD`, the `comptime`/`unrolled` filter run (58 passed), pre-push (green) and `nikaia fmt` on scratch copies.
   - Wasted: the first clippy run. I piped it into `head`, which filled with manifest warnings and hid the result, so I ran it again for its exit code (0).
   - Not done: a fails-before run for `an_unrolled_return_warns_nothing`; no binary in `target/bins` predates its fix.
4. Have `builder.md` give the clippy call as `cargo clippy ... >FILE 2>&1; echo $?`, chained with pre-push in one background call. That would have saved one round here.
5. What the issue lacked:
   - `wrong I7`: item 2 is listed as still warning, but b23f2b4b05 (2026-12-23) had fixed it by this run's HEAD.
   - `rules-gap`: the issue names only a body `comptime`; a file-level one (`comptime top = 5`) printed the same warning, and a sibling-form probe would have shown it.
   - `knowledge: Lowering | A comptime becomes a Rust const in two places, Stmt::Comptime in emit_stmt.nika and Item::Comptime in emit_item.nika, so a change to one usually needs the other.`
6. Trap:
   - `Fact: Core | Never pipe clippy into head: manifest warnings such as "unused workspace dependency" fill the lines first, so write its output to a file and read the exit code.`
7. For the next builder in this area:
   - `Fact: Rustc lints on generated code (new) | Key files are emit_stmt.nika, emit_item.nika and emit_function.nika (the allow(unused_braces) on per-type copies); pin "no warning" with an empty .stderr beside the .stdout.`
   - `Fact: Rustc lints on generated code (new) | nikaia test --project tests/compiler --filter comptime --filter unrolled --filter T_fields ran 58 tests, all passing (2026-12-24, the tree committed as 2b3a946a).`
