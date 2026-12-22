1. **What cost the most:** the checker hang on `.max(...)`. A foreground `nikaia test` sat for 10 minutes before it moved to the background, and finding the cause took a gdb backtrace. Next came finding a form that runs two children at once with no error and no warning: `process::run` in `async` draws NK2127, `async a.wait()` NK2107, and a `keep` helper NK2104; `async(detached)` works. Then `eprint` escaping the estimate table.
2. **What I looked up:** that `process::Output` already holds `user_time` and `system_time` (the issue thought a std call might be missing). The `async` value form and NK2104/2107/2127 in the spec's code table. That `eprint` escapes untrusted text. That `fs::Root::Dir(".")` refuses absolute paths, so samples had to go under `target/`. Where the published ratios live: `origin/bench-history:history.tsv` and `full.tsv`.
3. **Checks:** `nikaia check` on a scratch copy, the dry runs, one short live run, the test at both settings, pre-push and the warnings census. The second `nikaia test` after a bless was wasted: it hung on the `.max` line for 10 minutes.
4. **One change:** in builder.md, "probe the `async`/process forms with `nikaia check` on a scratch copy under `timeout 60`; a check over 30 s is a prover blow-up: get a gdb backtrace, don't wait".
5. **What the issue lacked:**
   - `broke I7`: it said "a missing std call is a Found" without checking; `process::Output` already carries rusage.
   - `rules-gap`: item 5 needs three runs an hour apart, which a builder can only do by idling in the background. Nothing says whether that is meant.
   - `knowledge: Benchmarks Game | the published per-day ratios are in origin/bench-history history.tsv, and the last full run's rows in full.tsv`.
6. **Traps:**
   - Fact: Scripts | `eprint`/`eprintln` escape untrusted text (anything from process output or a file), so a table with tabs or newlines meant to be read goes to `print`.
   - Fact: Core | two children waited at once without a warning: `process::spawn` both, then `async(detached) fn { c.wait() }` each and `join()`; `process::run` in `async` draws NK2127, and a `keep` helper a false NK2104.
   - Fact: Scripts | `fs::Root::Dir(".")` refuses an absolute path (Outside), so a script's file arguments are given relative to the directory it runs in.
7. **For the next builder here:**
   - Fact: Benchmarks Game | `game.nika --time --scope full.tsv --runs 41 --samples F [--together] PROBLEM`, run from the repository root with the files under `target/game-bench/exp/`, takes 4–33 s per problem (2026-12-21, 55235f77).
   - Fact: Benchmarks Game | 2026-12-21, 55235f77, 3 sessions an hour apart plus a 3 s busy loop on core 0: the per-round user+system ratio moved at most 23‰ under the burst, per-round wall at most 72‰, the ratio of medians at most 138‰, and the fastest-run ratio differed 110–121‰ between sessions.
   - Fact: Benchmarks Game | fannkuch-redux speed.nika against C on this 4-core VM is 1.27–1.34 (2026-12-21, 55235f77), against 8315 in history.tsv on 2026-12-19.
