1. **Most time:** the first real `--watch` run. Compiler warnings quoting `drive.nika` source lines (holding `"WAKE STOP "`) went into `driver.out`, and a substring match restarted the dry run for 5 minutes until the tool timeout. Second: the test's kill, where dash's `kill -s KILL -PID` failed silently and a re-bless showed a wrong expectation.
2. **Looked up:** how `drive_waiter_start` already detaches a process (`sh -c '( … ) &'`), how `drive_actions.nika` runs drive in a lane under `target/drive-test`, that `process::run`'s `env:` adds to the environment, and that `drive.nika` is not in `fmt`'s style on HEAD.
3. **Checks run:** `nikaia check` of the script, the stub-based manual runs, the new test (blessed 3 times), `--both-settings`, the 51 tests that name `drive.nika`, and `pre-push`. Wasted: the first hung manual watch and one bless with the broken kill.
4. **Change that would have saved most:** builder.md (or Core) should say that a script's `nikaia run` writes its compile warnings, with quoted source lines, to stderr. Any watcher of a driver's output must match lines at their start.
5. **What the issue lacked:**
   - `rules-gap`: the *Done when* needs a long-lived driver to watch twice and to kill, but a `--dry-run` driver ends in seconds. A note that a stub compiler stands in for it would have helped.
   - `knowledge: Scripts | a session leader killed after its parent is gone stays a zombie, which kill -0 reports alive; check the state with ps -o stat=.`
6. **Traps:**
   - `Fact: Scripts | /bin/sh is dash here, whose built-in kill refuses -PID ("Illegal option"); kill a process group with /usr/bin/kill -KILL -- -PID (process::run("kill", ...)).`
   - `Fact: Scripts | nikaia run prints the script's compile warnings, which quote source lines, to stderr, so a watcher of a script's output matches its marker lines at their start, never as substrings.`
   - `Fact: Probes | a scripts/drive.nika test can stand a stub shell script in for target/fast/nikaia in an fs::scratch() directory and run the repository's drive.nika there by absolute path (tests/compiler/tests/drive_watch.nika).`
7. `Fact: none` (no topic section named; work was in `scripts/drive.nika` and `docs/supervisor.md`).

The report and `drive_watch.nika` changed on disk after my commit (8a817d70). I did not make those changes; whoever did should check them against the committed versions.
