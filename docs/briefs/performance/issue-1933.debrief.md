1. **What cost the most:**
   - Rewriting the issue's text forms, which are refused today (`chars()` draws NK1353, `s[i..<j]` draws NK1214), into views and `between`, and then designing which shapes the check accepts.
   - Building a callgrind harness for the yaml load benchmark, from a copy of `bench.nika`. Each measurement took about 3 minutes.
   - Scanning 23 compiler `.nika` files with `nikaia check` one by one. Two files ran past 300 s and the scan never finished.
2. **What I looked up:**
   - The `CheckFinding`/`CheckEdit` shape and how `nikaia fix` applies an edit.
   - Where to call a block check from: `check_core_block`.
   - The `fix_writes_*` test pattern and `--bless-stderr`.
   - The text forms in use today: `s.scalars`, `s.between`, `start().forward(bytes:)`. Also that `Bytes::text()` throws and there is no postfix `?`.
3. **Checks run:**
   - Run: `lower-std` twice (fixpoint), the build, the 4 new tests, the fails-before run on the old binary (0 warnings), the 83 existing candidate tests, `pre-push`, and two callgrind runs.
   - Wasted: the scan of the compiler files. It was too slow per file and never finished.
   - Partly wasted: the after-run with `fold` sized. It disproved the issue's premise, which a caller tree on the baseline would have shown first.
4. **One change to builder.md:** when an issue names a cost's suspected source, run `callgrind_annotate --tree=caller` on the baseline before building the cure.
5. **What the issue lacked:**
   - `wrong I7`: the 6.52 G total and 4.17 % grow share are stale (5,044 M and 1.46 % on 2026-11-21, ebbc71991). The growth comes from `Text::write_str` and the benchmark's `dump`, not from `fold`.
   - `broke I5`: the probe's forms `s.chars()` and `raw[i..<i+1]` are refused today.
   - `wrong I7`: `fold` pushes literals and calls `push_between`, so by the issue's own rule NK1385 cannot flag it.
   - `knowledge: Core | sizing a small String with capacity costs a malloc and free that String() avoids, so room ahead only pays for long outputs.`
6. **Traps the next builder will meet:**
   - `Fact: Core | nikaia check on some compiler .nika files takes over 300 s; scan a set of files with a single run (lower-std output), not per file.`
   - `Fact: Lowering | a block check is called from check_core_block in check_core_stmt.nika, and a new check file lowers to lowered/<name>.rs and adds a mod to lowered.rs.`
7. **For the next builder in this work area:**
   - `Fact: Performance | yaml load benchmark: build benches/yaml/load/load.nika against packages/yaml with checks off on the 10 MB large input, then callgrind; 2026-11-21 at ebbc71991: 5,044,450,663 Ir, Vec<u8>::grow 73.6 M (1.46 %), its callers Text::write_str 67.7 M and dump 10.9 M.`
   - `Fact: Performance | yaml fold sized with String(capacity: raw.len()): 5,229,461,615 Ir (+3.7 %, all of it in malloc and free), 2026-11-21 at ebbc71991, so leave it unsized.`
