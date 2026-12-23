Result: done
Files: benches/perf.baseline scripts/perfgate.nika tests/compiler/tests/perfgate_cpu.nika tests/compiler/tests/perfgate_cpu.stdout
Commit: perfgate: a nikaia line names its CPU level, and fannkuch-redux and reverse-complement are counted at x86-64-v3
Body: `cpu=LEVEL` on a `nikaia` line of benches/perf.baseline builds the program with `nikaia build --cpu=LEVEL`; without it the build is as before. New rows on callgrind-x86_64, digests recorded by `--bless` on them alone: fannkuch-redux-v3.nikaia 23270516 and reverse-complement-v3.nikaia 4838225 (fasta 250000 as input; its output is the Rust entry's). No recorded count was changed. Left out: benches/brc/fast-unsafe.nika (`Crc32c`), which does not build today; no other file in benches/ uses `target::has`.
Fixes: #4758
Tests: `nikaia test --project tests/compiler --filter perfgate` 3 ok (perfgate_cpu, perfgate_baseline, perfgate_trust). `perfgate.nika -- --only fannkuch-redux,reverse-complement-v3` under callgrind: green; with 6f73ebfc0 reverted in a copy of std (NIKAIA_SYSROOT): fannkuch-redux-v3.nikaia 28539038, +22.64 % over 1%, red, while fannkuch-redux.nikaia stays green. The other rows were not counted.
Gate: green
Deviation: none
Found: a file from `fs::map` handed to a method whose parameter is `Bytes` stops with NK1343 (Rustc output: mismatched types), found on benches/brc/fast-unsafe.nika:264 `all.scan(b)`, which therefore does not build. Probe, run as `nikaia run v.nika` beside an m.txt written by `echo hello`: `use std::fs\n\nstruct Table {\n\tused: i64,\n}\n\nimpl Table {\n\tfn scan(mut self, b: Bytes) -> i64 {\n\t\treturn b.len()\n\t}\n}\n\nfn main() throws {\n\tlet b = fs::map("m.txt", fs::Root::Dir("."))\n\tlet mut all = Table { used: 0 }\n\tprintln(f"{all.scan(b)}")\n}`; gives `error[NK1343]: Internal compiler error.` at `all.scan(b)`, should print 6, as it does with `b: ref Bytes` or with `fs::read` in place of `fs::map`. `self` and `ref self` in place of `mut self` fail the same; a free function `free(b: Bytes)` builds. Traced: the call is lowered to `all.scan((&b).bytes())` against `fn scan(&mut self, b: &[u8])`, the free function's to `free(&b)`; suspected: the `FactWrap::MappedBytes` wrap (crates/nikaia-compiler/src/emit_exprs.nika) chosen for a method argument that is only lent; what sets that fact at the call would settle it.
Needs: none
Changelog: The performance gate counts a program at a named CPU level (`cpu=x86-64-v3` on a `nikaia` line), with rows for fannkuch-redux and reverse-complement at x86-64-v3
Issue: complete
Comment: #4758 The v3 rows are kept to `callgrind-x86_64`, and no automatic run counts them: CI counts the gate on arm64 only, and the driver's short check counts only `brc.nikaia`, `check.gate` and `check.chain`. They go red when `scripts/perfgate.nika` is run by hand on x86-64. Counting them in the driver means adding `fannkuch-redux-v3` to its `--only` list in scripts/drive.nika (`drive_watch_tests`).
Friction: none
Reviewed: 5c2dce52f268334841c159d3660feb0b5868450f1d62e2465d024793ad2c5739
Pushed: local 483b934de487bde5e05a2bdbe33bdd206e3bf0c6
Disk freed: scratch probes deleted; target/nikaia-project-tests 3.4G, / has 11G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
