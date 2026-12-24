1. **Cost:** reading the input. `qa-input.txt` and `suite.log` are mostly unused-dependency warnings, so finding the failed tests and clippy's cause took several reads; about $0.27 in total.
2. **Lookups:** the tests' exit 1 hid the compile error, so I had to run `gate.nika --dry-run` by hand in a temporary repository to see NK1101. The input could have handed me that line.
3. **Checks:** `--filter gate_` (11 passed), clippy (exit 0) and pre-push were useful. The `cargo clippy` run just before the exit-code run was redundant. I did not rerun the perfgate, workgate or solver tests that name `gate.nika` after the fix.
4. **One change:** have the driver strip `unused dependency` blocks from the input, and print a failed test program's standard error. That would have shown NK1101 at once.
5. **The brief lacked:**
   - `rules-gap`: the gate tests' output did not include the nested run's compiler error.
   - `rules-gap`: clippy's step line did not say clippy-driver was killed by SIGKILL.
6. **Traps:**
   - `Fact: Scripts | A test that runs a script and prints only its stdout shows a script compile error as bare "exit 1" with missing lines; run the script by hand (for gate.nika: --dry-run --base HEAD in a temporary git repo) to see it.`
   - `Fact: Scripts | A merge of develop into a lane can combine a changed function signature with a new call of the old one in scripts/*.nika without a conflict, and only running the script or its tests shows it (gate.nika, a86f2dac, 2026-12-24).`
   - `Fact: Core | A red clippy step saying "could not compile" with no error[...] line may be clippy-driver killed by SIGKILL; look for "signal: 9" in suite.log before looking for a lint.`
7. `Fact: none`
