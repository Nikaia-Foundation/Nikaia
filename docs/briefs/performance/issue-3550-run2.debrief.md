1. **Most cost:** counting the "before" build. The program manifest takes winnow-grammar's rev from `env!("NIKAIA_RUNTIME_WINNOW_GRAMMAR")`, baked into the compiler, so `NIKAIA_SYSROOT` with the old `Cargo.toml` and `Cargo.lock` gave NK1343 (two `winnow_grammar` crates). That took two failed builds and a `cargo` wrapper on `PATH`. Next most: hand-parsing callgrind's `--dump-instr` output (mawk has no `strtonum`, so I used perl).
2. **Looked up:** where the rev comes from (`crates/nikaia/src/project.rs:5724`). Also that `benches/map/measure.nika` already holds the 1brc manifest and the runtime config, and that the pin commit's message already had a before/after count.
3. **Checks run:** two callgrind counts, two `--dump-instr` runs, objdump of the hot function, pre-push, and the commit dry run. Wasted: the first before build (plain sysroot) and a first `cargo` wrapper that edited the wrong cwd.
4. **Brief change:** for a "count before and after a pin" item, the brief should give the way to build the old pin with the HEAD binary, or say that the pin commit's own count is enough.
5. **What the issue lacked:**
   - `wrong I7`: the 2026-12-11 comment claimed two `split_at` checks run a row. Only one did (`cmp;ja`); the `sub;jb` is on the `dec` read's cold path and ran 0 times at both pins.
   - `broke I5`: "the two `split_at` branches gone from the hot function" is not a property that can hold. One branch stays, cold. The condition should say "executed per row".
   - Also my own inconsistency: I reported `Result: done` although that condition, read literally, holds only in part; I put the gap under `Deviation:`.
   - `knowledge: Measuring | a program's winnow-grammar rev is baked into the compiler binary, not read from the sysroot.`
6. **Traps:**
   - `Fact: Measuring | To build a program at an older winnow-grammar pin with the HEAD binary, put on PATH a cargo shim that seds the rev in target/nikaia/build/<pkg>/Cargo.toml and then runs the real cargo; NIKAIA_SYSROOT with the old Cargo.lock alone fails NK1343 with two winnow_grammar crates.`
   - `Fact: Measuring | Per-instruction counts come from callgrind --dump-instr=yes and a perl pass over its relative addresses (mawk lacks strtonum); join them with objdump -d -l of the function's nm -S range to see whether a panic branch is executed.`
7. **For the next builder in Measuring:**
   - `Fact: Measuring | examples/1brc.nika, 1M rows, measure.nika manifest, user-pool 1, blocking io, RUSTFLAGS debuginfo=1: 151,533,935 Ir at winnow-grammar 9562bd0 and 142,001,688 at da60154 (2026-12-20, develop 77abe7f4e); mispredicts 1,021,502 then 781,653.`
   - `Fact: Measuring | The hot function of examples/1brc.nika is winnow_grammar::rt::accepted<...parse_file_pieces...>; at da60154 its only split_at panic branch (the dec fallback) runs 0 times a row (2026-12-20, 77abe7f4e).`
