Result: done
Tests: `perfgate.nika -- --digests` green; `perfgate.nika -- --only brc.nikaia,check.gate,check.chain,check.project,fannkuch-redux-v3.nikaia,reverse-complement-v3.nikaia` green; pre-push on the three staged files showed no red step
Gate: green
Deviation: changed the recorded output digest of `check.drive` in `benches/perf.baseline` (no count or tolerance), because the output echoes the edited index `0..<157`; the compiler from before the range commit reproduces the old digest on the old file
Found: perf gate rows well under their baselines, a notice that fails nothing: "Perf: stale check.chain check.project check.project.all (more than 10 % under the baseline: re-record them)"
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: diffing the `check --bounds` output of the old and new compiler printed all the warnings into the context instead of only the differing lines
Pushed: local 11c03225541ba95cc6fe9b6a468739cd89571eec
Commit: Perf gate: the frozen inputs write a range's end, `0..<n` (#5963)
Files: benches/compile/drive.frozen benches/compile/project/src/item.frozen benches/perf.baseline

> The two red perf gate steps now pass. I committed the fix locally as `11c0322554` and did not push.
> 
> **Cause:** the commit that made a bare `a..b` an error (`f6c78eaf`, "A bare `a..b` is refused, and names `a..=b` and `a..<b`", #5963) did not update the perf gate's frozen inputs. Two of them still had a bare range:
> - `benches/compile/drive.frozen`: now `0..<157`
> - `benches/compile/project/src/item.frozen`: now `0..<n`
> 
> **Baseline:** I also changed the recorded output digest for `check.drive` in `benches/perf.baseline`, but no counts or tolerances. The command prints the text of each index it proves, so one line now shows `0..<157`. The compiler from before that commit, run on the old file, gives exactly the old digest, and that line is the only difference from the new output.
> 
> **Checks:**
> - `perfgate --digests` is green.
> - The `--only` rows from the red step are green.
> - The pre-push checks passed on the three staged files.
> 
> **Not changed:** the perf gate reports `check.chain`, `check.project` and `check.project.all` as more than 10 % under their baselines, so they could be re-recorded. That is only a notice and fails nothing, so I left them.
