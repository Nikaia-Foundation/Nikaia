**1. Biggest cost:** `qa-input.txt`, where `signal: 9` sits under two very long `rustc` command lines, and the clippy run and drive tests (225 s for the tests and warnings) took most of the wall time.

**2. Lookups the brief could have handed me:** that the red was an out-of-memory kill (from `dmesg`), and where `drive.nika` starts clippy and caps compiles (`drive_watch_tests`, `drive_check_builds`). The previous QA debrief had already found the kill.

**3. Checks:** clippy alone, `drive_package*`, `drive_merge_check`, warnings and pre-push; none wasted. I did not run the new test line against the old script, and I never ran clippy with `-j` itself, so its time and peak memory are unmeasured.

**4. One change:** have the driver put a failed step's signal or exit status at the top of `qa-input.txt` and cut long command lines.

**5. What the input lacked:**
- `rules-gap`: it did not say clippy was killed rather than failing a lint.
- `rules-gap`: the previous QA run's finding of the same kill was not carried into this input.
- `knowledge: Core | A clippy step reading "process didn't exit successfully" with "signal: 9" is a memory-cgroup kill, which dmesg confirms.`

**6. Traps:**
- `Fact: Core | A red clippy step with "signal: 9, SIGKILL" and no lint line is an out-of-memory kill; rerun clippy alone before changing code.`
- `Fact: Core | The push check (drive_watch_tests) runs its heavy steps side by side, so a new memory-heavy step there needs a job limit such as drive_check_builds.`

**7. For the next run in this area:**
- `Fact: CI and caches | The claude-code-bash memory cgroup limit is 14002172 kB, and each clippy-driver on nikaia-compiler held about 4.5 GB when killed (dmesg, 2026-12-26, at ad9bd0d9).`
- `Fact: CI and caches | cargo clippy --all-targets alone took 107 s, green (2026-12-26, at ad9bd0d9, uncapped jobs); the -j limit added in 97942d8e is not yet measured.`
