1. **Most time:** the build cycle, which took about 10 minutes. I also spent a few turns on a missing `.stderr` file. Plain `--bless` writes only `.stdout`; a new refusal test needs `--bless-stderr`. Besides that, one `--both-settings` run reported "the settings disagree" on six existing tuple tests. They passed when I ran them again, so I spent a re-run ruling that out.
2. **Looked up:** where the tuple-pattern path turns off (the early `return` into `tuple_let` in `check_binds.nika`), how `Stmt::Let`'s `shape` is encoded (read from `nested_pattern_parts`), and the NK1153 message builder in `check_buildtime.nika`. The issue's suspected function was right; it just didn't say that the destructuring branch returns before the registration code is reached.
3. **Checks:** the probe on the old and new binary, the two new tests (fails-before and after), the `an_empty_list`, `tuple` and `pattern` filters, a fixpoint `lower-std`, clippy on `nikaia-std`, and pre-push. Two were wasted: the first `--bless` attempt, and the `tuple` re-run caused by the flaky disagreement.
4. **One change:** in builder.md's test-program bullet, say: "a new `.stderr` test is written with `nikaia test --filter NAME --bless-stderr`; `--bless` alone writes no `.stderr`".
5. **Issue:**
   - `knowledge: Core | check_core_stmt_let returns into tuple_let for any multi-name or nested pattern, so per-let registrations placed after that return never see destructuring lets.`
   - Otherwise complete: the probe, the expected NK1153 and the suspected function were all correct.
6. **Facts:**
   - `Fact: Core | A new refusal test's .stderr is created with nikaia test --filter NAME --bless-stderr; plain --bless skips a test that has no .stderr yet.`
   - `Fact: Core | A --both-settings "the settings disagree" on tests you didn't touch can be transient; re-run the filter once before treating it as yours.`
7. `Fact: none`
