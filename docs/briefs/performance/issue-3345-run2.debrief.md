1. **Most time:** the "before" count. My first try paired the old-pin sysroot with HEAD's compiler and failed with NK1343 ("multiple different versions of crate `winnow_grammar`"). It worked only with the saved binary under `target/bins/` from before the pin moved, plus an archive of that same commit. After that, the 16-unit regression: line attribution of inlined code (`grammar!` line, `list.rs` vs `memchr`) moves between builds, so it pointed nowhere.
2. **Looked up:** `brc.sh` is gone (replaced by `brc.nika`), and how `brc.nika` builds `1brc.nika` (manifest, `user-pool = 1`, input path). Also that the previous pin (8fdaf9c) lacked `may_be_empty`, and which saved binary predates the pin move.
3. **Checks:** two 6-build counts (after and before) and two `debug = 1` builds with `--dump-instr`. These were useful: they proved the guard was gone at 16 units. Then pre-push. Wasted: the first before-run with HEAD's binary, and the per-line diff, which was inconclusive.
4. **Change that would have saved most:** have the brief name the before setup: "old pin = 8fdaf9c; before = `target/bins/<sha>` built before 7ec22d85b plus `git archive` of that sha as `NIKAIA_SYSROOT`". Also say that `brc.sh` is now `brc.nika`.
5. **What the issue lacked:**
   - `broke I5`: Done when gives absolute targets (199.9/202.8) that later commits already beat, so it held without the change. It should ask for a delta against the pin before.
   - `wrong I8`-ish (stale path): the issue names `benches/brc/brc.sh`, which no longer exists.
   - `knowledge: Measuring | A before/after count across a winnow-grammar pin needs the compiler binary of each pin, since the macro crate is compiled into nikaia.`
6. **Traps the next builder will meet:**
   - Fact: Core | `join` on PATH is benches/overlap's bench binary (it panics with ParseIntError); use `/usr/bin/join`.
   - Fact: Measuring | `callgrind_annotate --auto=yes` line counts of inlined code move between two builds (the `grammar!` line, `list.rs:733` vs `memchr.rs:1163`), so compare objdump of the hot loop, not per-line totals.
7. **For the next builder in this area:**
   - Fact: Measuring | `1brc.nika` counts (1M rows, user-pool 1), 2026-12-08: at 4779a06f6, pin 3a1f20e, optimized/safe 163.9/165.8 at 1 unit and 176.7/179.7 at 16; at 4425f6fbc, pin 8fdaf9c, 166.4/168.4 and 175.2/178.2.
   - Fact: Grammar | Since 3a1f20e the fold drops its zero-progress guard at both unit counts, yet at 16 units the loop counts 1.5 Ir a row more with an unchanged branch count (2026-12-08, 4779a06f6); this is still open.
   - Fact: Measuring | `benches/brc/brc.nika` replaced `brc.sh`; its `table_builds` and `build_nikaia` are the recipe for counting one program by hand.
