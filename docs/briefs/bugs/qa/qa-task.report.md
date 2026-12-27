Result: done
Tests: `unproved.nika -- --check` on HEAD `ceaf9bff7e` with its saved binary passed all three packages (exit 0, 141 s, peak 3806 MB); the compiler package on an export of `1bfeb41b93` also passed (exit 0, 194 s, peak 2885 MB); no other checks were run, since nothing changed
Gate: green
Deviation: no commit, because no unpushed commit broke the step; the most likely cause is an out-of-memory kill, inferred from the kernel log and step durations
Found: `scripts/unproved.nika` does not say that its check was killed by a signal; on a kill it prints only `crates/nikaia-compiler/src: nikaia check failed:`
Found: the compiler package's unproved check peaks at 3806 MB on `ceaf9bff7e` against 2885 MB on `1bfeb41b93`; the change that causes it was not looked for
Needs: supervisor decision, should the driver run the unproved step with fewer jobs beside it, given the shared limit of about 13.4 GB?
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: a merge of `develop` and another build were running in the shared checkout during the run, so I had to export `HEAD` and wait for memory to free up before measuring
Pushed: none

> The red `unproved.nika` step passes on the current `HEAD` (`ceaf9bff7e`, with `develop` 0.0.1851 merged in). I found no unpushed commit that broke it and committed nothing. The tree is clean.
> 
> **The check just now** (all three packages, exit 0, 141 s):
> 
> | Package | index | overflow | division | pub-field |
> |---|---|---|---|---|
> | `nikaia-std/src` | 8 | 52 | 6 | 0 |
> | `nikaia-std/src/runtime` | 6 | 48 | 1 | 0 |
> | `nikaia-compiler/src` | 829 | 886 | 3 | 0 |
> 
> All are `current` against their ledgers.
> 
> **Why it was red:** most likely the check was killed for running out of memory while other jobs ran beside it.
> - The kernel log shows an OOM kill of a `nikaia` process holding about 2.9 GB, around the time the step failed. That timing is worked out from step durations.
> - On an exported copy of the previous `HEAD` (`1bfeb41b93`), the compiler package passed, peaking at 2885 MB.
> 
> **The risk has grown:**
> - The same run now peaks at **3806 MB**, about 900 MB more than before the merge. I haven't looked for which change in `develop` causes that.
> - The jobs share about 13.4 GB, and the driver runs this step alongside clippy, the perf gate and the `logic-sound` tests. It could be killed again, even though it passes alone.
> - If it does, the driver should run this step with less beside it. That changes the workflow, so I left it for the supervisor.
> 
> **Also seen:** when the check is killed, `unproved_walk` in `scripts/unproved.nika` prints only `crates/nikaia-compiler/src: nikaia check failed:` followed by nothing. It should say that a signal ended the process.
