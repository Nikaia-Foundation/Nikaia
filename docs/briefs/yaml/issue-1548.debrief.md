1. **Most time:** waiting on callgrind and the full bench (two runs of about 40 minutes each), plus two dead ends: the text-path parse refused with NK1187, and the extra FlowItem alternative. The extra alternative passed the bench but went exponential in `limits_depth_and_size`, which cost one package-test run.
2. **Looked up:**
   - ADR-374 D3/D4/D8 for text cuts, and the finding that none of it is built (NK1171).
   - That `here` over text isn't built (NK1187, #743).
   - The grammar builtins table in Part II 10: `bytes(p)` binds no names inside it.
   - Where the generated grammar Rust lives (`target/.../gen/yaml/yaml.rs`), and that `grammar::covered_bytes` runs `from_utf8`.
3. **Checks run:** a per-step `cmp.sh` (identical output on four inputs plus counts on deep, scalars and large), the yaml package tests, pre-push, and two full benches. Wasted: the count after the failed `bytes(..)` build, which reran a stale binary, and the facade/limits rerun that hit the 600 s tool timeout.
4. **One change:** make builder.md say that a grammar alternative which re-parses a failing sub-rule turns exponential with nesting depth, so it must be checked against `limits_depth_and_size` before anything is counted.
5. **What the issue lacked:**
   - `wrong I7`: the causes predate #2281, and the issue doesn't name the bench program's String per event (a fifth of large).
   - `broke I4`: #1518 is named as a wait in a comment while the body excludes it.
   - `knowledge: Measuring | the yaml events program must append to its output as events_saphyr.rs does, or f-strings dominate the row.`
   - `knowledge: Core | ADR-374 cuts (start/before/after/between/forward) are not built yet, so text slices still pay from_utf8.`
6. **Traps:**
   - `Fact: Probes | A grammar's bytes(p) binds no names inside p (only text(..) and a labelled span(..) do), so bytes(v:Rule) leaves v undeclared (NK1117).`
   - `Fact: Measuring | bench.nika counts tokens from the source at the end of its run, so editing a bench program while it runs puts the new token count into the old table.`
   - `Fact: Core | A grammar over text that uses here is refused (NK1187) until #743; a Bytes grammar's text(..) captures each pay from_utf8.`
