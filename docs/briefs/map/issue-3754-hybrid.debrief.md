1. **Most cost:** the first `lower-std` (9 min of wall time) and `measure.nika` (about 30 min). In turns, the most went to writing a per-instruction callgrind parser by hand: I got the `positions: instr line` columns wrong twice, and file names are also declared in `cfn=` lines.
2. **Looked up:** the brief could have handed me three things: how the earlier hybrid was built ("find by index, entry holding it"), that `debug = "line-tables-only"` goes under `[build.x86_64-linux]`, and that `measure.nika` keeps its binaries and `.cg` files under `target/map-measure/`.
3. **Checks:** run were `lower-std` plus its fixpoint, the `nikaia` build, `pre-push` with the files staged, `drive_proved`, `measure.nika`, `check --bounds/--asserts`, and four builds of naive (debug plus two hypotheses). Wasted: the `nikaia` rebuild and fixpoint, since the table is not used by the compiler, and the first `pre-push` run with nothing staged.
4. **Change:** builder.md could say that a std-only experiment can be built by editing the lowered `.rs` in `target/map-measure/<side>` and rebuilding one workload. That takes about 2 minutes, against more than 10 minutes for `lower-std` plus measure.
5. **Issue gaps:**
   - `rules-gap`: item 2 has no stop rule for a cause spread over LLVM's register allocation, with no single place to fix.
   - `knowledge: Measuring | callgrind --dump-instr output with positions "instr line" has the cost in the third column, and objdump -d -l joins it to source lines.`
6. **Traps:**
   - `Fact: Measuring | measure.nika's build copies in target/map-measure/{hashbrown,table} can be edited and one workload rebuilt with NIKAIA_SYSROOT=<copy>/crates nikaia build, to test a map.rs or lowered table.rs hypothesis without lower-std.`
   - `Fact: Measuring | Line tables for a bench build: add debug = "line-tables-only" under [build.x86_64-linux] in its nikaia.toml; the instruction counts stay the same.`
   - `Fact: Lowering | lowered/table.rs resize has an unused_mut warning on HEAD (2026-12-15), not caused by a table change.`
7. **For the next builder in this area:**
   - `Fact: Map table | Key files: crates/nikaia-std/src/runtime/table.nika, benches/map/switch.patch, benches/map/measure.nika, benches/map/README.md.`
   - `Fact: Map table | Measure command: nikaia run benches/map/measure.nika [-- naive], about 30 min for all seven workloads.`
   - `Fact: Map table | 2026-12-15, 619fe498: with the entry on the index, naive counts 394,974,859 Ir against hashbrown's 370,130,488 (+6.7 %), knuc +3.6 %, churn +4.5 %, std_map brc +4.2 %, 1brc +3.4 %.`
   - `Fact: Map table | 2026-12-15, 619fe498: naive's main closure does 21.8 stack-touching instructions a row against hashbrown's 11.6, and hashbrown's build inlines that closure into block_on.`
