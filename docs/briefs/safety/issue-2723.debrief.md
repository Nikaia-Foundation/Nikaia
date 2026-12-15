1. **Most cost:** the bootstrap round. A compiler `.nika` that calls a new `process::` fn gets NK1171 (unknown name), because the binary still carries the old `std.contracts`. I needed a stub lower-std and build, then the real calls restored and another round. Second: building the whole prover before scanning our scripts, which showed 219 sites, 9 of them direct run-time throws. Third: restoring the compiler files to HEAD after I decided to commit only the list.
2. **Looked up:** the D19 amendment's runner option table, the NK1308 kinds in `prover_walk`, where `emit_raw_sink_checked` lives, and that `String` in programs is `block::Text`, so a runtime fn's result passed to `IoError::Other` needs `Into::into`.
3. **Checks run:** lower-std cycles, the probe program, clippy on nikaia-std, `cargo fmt`, pre-push, and the D19 scan. Wasted: `cargo test -p nikaia-std --lib raw_sinks` (0 tests; runtime test blocks don't run that way) and building the whole prover before the scan.
4. **One change:** order "scan your own scripts/benches with the new check first" before building a sink rule that ships under warn. The result decides whether the run can land at all.
5. **What the issue lacked:**
   - The previous run's blocked report (driver hooks are shell command lines by design: `--merge-fetched`, `NIKAIA_DRIVE_MERGE_STEP`, `--proved-summed`) was not reflected in To build 6. `broke I6`: the decision was still open, so the issue was not `ready`.
   - `knowledge: Lowering | a new std fn called from the compiler's own .nika needs a bootstrap round, because std.contracts is embedded in the binary.`
   - `knowledge: Lowering | comparing with a concatenation (entry == item + "!") lowers to a Text::from(...) that clippy's cmp_owned refuses in runtime/lowered; compare with len/starts_with/ends_with instead.`
6. **Traps for the next builder:**
   - `Fact: Lowering | a std.contracts entry for a runtime fn the compiler's .nika calls needs a stub lower-std and build round first, else NK1171 on the old binary.`
   - `Fact: Lowering | a runtime fn returning String, passed by emitted code into IoError::Other, needs ::std::convert::Into::into, else rustc NK1343.`
   - `Fact: Core | cargo test -p nikaia-std --lib runs no Nikaia `test` blocks of runtime/*.nika; probe the fn with a small program instead.`
7. **Work area (raw sinks / safety):**
   - `Fact: Raw sinks | the D19 list lives in crates/nikaia-std/src/runtime/raw_sinks.nika (process::shells, runners, runner_operand), committed 52d677a6 on 2026-12-12; the prover half is in docs/briefs/safety/issue-2723.wip.diff.`
   - `Fact: Raw sinks | the D19 scan on 2026-12-12 (commit 52d677a6's parent) gave 219 findings in scripts/benches, 9 direct; list in docs/briefs/safety/issue-2723.wip.findings.txt.`
