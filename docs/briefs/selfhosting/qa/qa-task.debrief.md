**(1) Cost:** finding why `brc.nikaia` was over: ruling out the six commits (lowering and std), reproducing the count, then diffing callgrind profiles down to `__tunables_init`. The waits were the two gate runs.

**(2) Lookups:** that `origin/develop` already held the fix (a3c3ec96bd). I only saw it in a long `git log` I had run for something else. Also how `perfgate.nika` builds and counts brc.

**(3) Checks:** the brc-only gate run, the three-row gate run, `perfgate_baseline` and pre-push were all useful. None was wasted. `perfgate_baseline` was not run against the unfixed script.

**(4) One change:** `qa-task.md` should say: for a red step, first run `git log HEAD..origin/develop` on the failing script and its baseline, because the fix may already be there.

**(5) Issue:**
- `rules-gap`: the input did not say that the lane's HEAD was behind `origin/develop` on the gate script.
- `knowledge: CI and caches | A perfgate count includes glibc's walk of the environment unless the script has bare_env (a3c3ec96bd).`

**(6)**
Fact: Core | A check red on a lane may already be fixed on `origin/develop`: run `git log HEAD..origin/develop -- <the check's script>` before searching for a cause.

**(7)**
Fact: CI and caches | Without `bare_env`, brc.nikaia counted 16,316,021 with the container's environment and 16,142,483 under `env -i`, against a baseline of 16,120,481; the parse loop was 13,489,383 in both (2026-12-23, at 8de78bcc5d).
Fact: CI and caches | With a3c3ec96bd applied: brc.nikaia 16,166,555 (+0.29 %), check.gate 1,050,972,045 (−1.10 %), check.chain 564,900,369 (−1.63 %) (2026-12-23, 976d8a5f1b).
Fact: CI and caches | The gate leaves its callgrind files in `target/perfgate/out/<row>.<pid>.callgrind` and its binaries in `target/perfgate/bin/`, so `callgrind_annotate` can diff two runs without rebuilding (2026-12-23, 976d8a5f1b).
