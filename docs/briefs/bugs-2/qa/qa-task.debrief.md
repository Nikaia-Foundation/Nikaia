1. **Cost:** waiting on two long runs, the 796 changed tests (30+ min) and `warnings.nika` over 932 files (45+ min). Both were needed partly because `suite.log` kept only the last 200 lines.
2. **Lookups:** how the driver builds its changed-test filter list (`drive.log`, `LOCAL tests` line), that `warnings.nika` with no paths counts nothing, and that `red/batchE` already had the fix.
3. **Checks:** the warnings run, touched tests, pre-push and clippy were useful. Wasted: a warnings run with no arguments (0 files), one that hit the 10-minute limit, and most of the 796-test rerun (one load timeout).
4. **Change:** have `drive_qa` put every failing test name and every warning file header into `qa-input.txt`, ahead of the tail.
5. `broke I5`: `qa-input.txt` named one of the four failing tests and showed no stderr for its exit 101.
5. `rules-gap`: the input did not say that another lane (`red/batchE`) had already fixed the same warnings.
6. `Fact: Core | Before fixing a red gate in QA, run git fetch and git log --all --grep on the failing file or script: the red lane may already hold the fix, to cherry-pick with -x.`
6. `Fact: Core | nikaia run scripts/warnings.nika with no paths counts 0 files and prints green; pass the changed .nika paths.`
6. `Fact: Core | A pkill -f pattern can match the Claude CLI and is refused; take the PID from ps and kill that.`
7. `Fact: CI and caches | 2026-12-23, 40ee976f: the driver's 796 changed tests rerun by --filter from drive.log's LOCAL tests line gave 795 passed, release_builds_the_program_optimised timing out at 300 s under load and passing alone.`
7. `Fact: CI and caches | 2026-12-23, 40ee976f: warnings.nika over 932 changed files takes over 45 minutes, much of it the packages/logic test files checked one by one.`
