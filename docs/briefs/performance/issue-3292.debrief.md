1. **Most turns:** porting about 400 lines of `brc.sh`/`humans.sh` to `brc.nika` by hand, then getting it through `check`. A typed closure would not parse, so I replaced it with a regex edit, and that edit broke `rows.split("\n")`, which caused several error rounds. After that came NK1350 (`.clone()` on a Copy struct) and NK2105. The two real runs at 20 000 rows (`--tsv`, then the table) took wall time, not turns.
2. **Looked up:** whether `tools/bench-history.nika` is lowered (it is not, so no `lower-std`); how `commit.nika` handles deleted files; that `--rust-from` only takes relative paths (`fs::Root::Dir(".")`); and the whole yaml model (`bench.nika`, `bench_yaml_tsv`), which I read whole.
3. **Checks run:** `nikaia check` and `fmt`, both dry-runs, the real `--tsv` and table runs, the three bench tests with `--both-settings`, `pre-push` twice, `commit.nika` dry-runs, the yaml check of the workflow, and the workflow's key and grep lines run by hand. Wasted: one `grep -rn` over the whole tree that included `target/` and hit the timeout (the Grep tool did it in seconds), and one plain `nikaia run` of a test file (it is refused; `nikaia test --filter` is needed).
4. **One change:** say in builder.md that a closure parameter cannot carry a type (`fn(x) { }` only; write a top-level `fn` instead), and that a regex rewrite of a call name must anchor on word boundaries.
5. **What the issue lacked:**
   - `rules-gap`: whether history rows hold per-row figures or totals. Per-row mispredictions are fractions and `append` takes i64 only, so I had to decide.
   - `rules-gap`: whether the C++ entry counts as "the best Rust entry".
   - `broke I9`: *Done when* needs a dispatch on Actions.
   - `knowledge: Core | tools/bench-history.nika is run by nikaia run and is not lowered, so changing it needs no lower-std.`
6. **Traps:**
   - Fact: Syntax gaps | A closure with typed parameters or a return type (`fn(p: String) -> String throws {}`) does not parse; write a top-level fn.
   - Fact: Core | `nikaia run tests/compiler/tests/X.nika` is refused; run a test program with `nikaia test --project tests/compiler --filter X`.
   - Fact: Core | `nikaia fmt --check` already fails on `benches/brc/{naive,fast,fast-unsafe,scan}.nika` at HEAD (4-space indents), and pre-push only runs `cargo fmt`.
7. **Next builder in this area:**
   - Fact: Benchmark history | Files: `benches/brc/brc.nika` (`--tsv [--rust-from F] [--dry-run]`), `tools/bench-history.nika`, `.github/workflows/bench-history.yml`, and the tests `bench_brc_tsv` and `bench_history_page`.
   - Fact: Benchmark history | Measured 2026-12-06 on e405e8be's tree, `brc.nika -- 20000 --tsv`, at 16 units: `fast-unsafe.nika` 4.63 M instructions, `ai2` 5.53 M, `human-beowolx` 4.28 M.
   - Fact: Benchmark history | A warm `brc.nika -- 20000` table run takes about 10 to 15 minutes on 4 cores, and its work directory `target/brc-bench` is 93 MB.
