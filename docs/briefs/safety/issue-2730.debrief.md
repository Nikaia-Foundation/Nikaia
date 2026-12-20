1. **Most cost:** the fuzz tool reported 13 "generator faults" with empty lines under each. `nikaia test` writes its error text to stderr after stdout's `test result` line, so my parse of stdout + stderr gave empty failure blocks. Only a manual rerun of one program showed they were real NK1207 findings. Second cost: my raw-sink rewrites broke the compile on their own (a moved name, a view handed back by a generic helper, `.clone()` on a literal), which took three passes to get 262 variants down to 5 "not checked".
2. **Looked up:** that ADR-proof-kani-v1 D7 changed on 2026-12-11 (build at `off`, no debug assertions), and the panic text of ADR-prover-checks-v1 D14. Also the language points I tripped on (`test` is reserved, `..` is inclusive, `else =>`, `mut xs: Vec` and not `ref mut`, no `as_str`), and the `fs::scratch()` and `env::current_exe()` pattern for tests that run a script (`adr_rename.nika`).
3. **Checks run:** `nikaia check` and `run` probes, two 200-program fuzz runs, the full variant run, the two tests at `--both-settings`, and `pre-push`. Wasted: the first 200-program run, whose finding lines printed empty; one `nikaia run` on a test file, which is not the project's entry.
4. **One change that would save the most:** builder-facts should say that `nikaia test` prints the failure text on stderr and the names on stdout, so a tool that parses it runs `sh -c '... 2>&1'`.
5. **What the issue lacked:**
   - `wrong I3`: it counts 19 tests that expect NK1308; there are 31.
   - `wrong I3`: it orders `-C debug-assertions=on`, which ADR-proof-kani-v1 D7 replaced with `--optimization=…:off`.
   - `rules-gap`: no rule asks a tool-building issue to say whether a refusal by a claim shown false counts as found.
   - `knowledge: Core | a test that runs a script copies it into fs::scratch() and runs it with dir: there (adr_rename.nika)`.
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test` writes each failure's error text to stderr after stdout's `test result` line, so parse the two streams merged (`2>&1`), not concatenated.
   - Fact: Syntax gaps | `test` is a reserved word and cannot name a parameter or a loop variable.
   - Fact: Core | `nikaia run FILE` on a file under `tests/compiler/tests/` is refused (it is not the project's entry); use `nikaia test --project tests/compiler --filter NAME`.
7. **For the next builder in this work area:**
   - Fact: Ledger and bounds proofs | `scripts/prover_fuzz.nika -- --seed 1 --count 200` ran in 1m29s and found 13 programs, all one defect: NK1207 with the counter at -1 on a `while` whose body is never reached (2026-12-12, commit acfca341).
   - Fact: Raw sinks | `scripts/raw_sink_variants.nika` over all 31 NK1308 tests ran in about 14 s: 262 variants, 257 kept NK1308, 0 lost, 5 not checked (2026-12-12, commit aa886edc).
