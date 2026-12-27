1. **Most turns:** tracing which function to use as the per-file dump trigger (about 10 turns through `contracts/mod.rs`, `check/mod.rs` and `sysroot.rs`). Then I looked at the dumps the supervisor's run had left on disk: all 274 per-file dumps were already there. Reading `target/analysis-cost/` first would have saved those turns.
2. **Looked up:** where the run's output was (`target/analysis-cost/files.callgrind.*`) and when it ended, the order `bounds_tools` checks files in, how to convert an `i64` to `f64` in Nikaia (`as f64` works; `.to_f64()` and `.to_i64()` do not exist), and which commit built the binary that ran.
3. **Checks:** the reader on the dumps (needed), a full-row read for the fits (needed), callgrind_annotate on the smallest file's dump (needed for the cause), the two `analysis_cost` tests, and pre-push. Wasted: two awk fits that broke because awk compared numbers as strings, and one bless I had to redo after fixing `grouped()`.
4. **Change that would save the most:** when an issue continues a long run, the brief should give the run's output path and its end time, and say to check whether the output is complete before building anything new.
5. **What the issue lacked:**
   - `wrong I7`: the comment said `check_tools_file` fires once only. The run has 274 such dumps; the comment read it at 00:18, while the run went on until 00:59.
   - `broke I7`: the comment's cause ("the files are walked inside the ledger, not in `check_tools_file`") was not marked `traced` or `suspected`. Both walks exist.
   - `knowledge: Measuring | callgrind writes the dumps of a --dump-after run one by one while it runs, and the last one is "Program termination"; check that it exists before reading the run.`
6. Facts:
   - `Fact: Measuring | A cost fixed per file makes "instructions per line by size" fall with file size, so judge growth by the slope of a fit, not by the ratio.`
   - `Fact: Scripts | grouped() in analysis_cost.nika printed "-,265" for negatives before 587d7cd0; check other copies of this helper for negative numbers.`
   - `Fact: Core | A report field such as "Disk freed: none (…)" reads as content; I wrote one like that this run, so put the figures in Tests: or Body: instead.`
7. Facts for the work area:
   - `Fact: Checker cost at scale | Read: nikaia run scripts/analysis_cost.nika -- --files --read target/analysis-cost/files.callgrind --sample 24 (about 1 minute); the output comes from a 3 h 45 min run of develop 9fe994126 on 2026-11-21/22.`
   - `Fact: Checker cost at scale | 2026-11-22, 9fe994126: the file checks cost 305.1 G over 207,743 lines, 676 M fixed per file plus 578 k per line; the ledger's walks cost 132.8 G more.`
   - `Fact: Checker cost at scale | The fixed cost per file is views::result_package (215 M) and check_core_place_returned (210 M), both package-wide (files.callgrind.275, sources.nika).`
