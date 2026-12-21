1. The most time went to the first look at the red. The input gave one perf row and no commit, so I compared baselines and diffs by hand, then ran callgrind on three saved binaries. The decisive step was a 24 s `perfgate --only check.gate` rerun, which I should have done first.
2. I looked up three things the brief could have handed me. One was the fact that `qa-input.txt` is under `quick/`, not `priority/` as the brief text says. Another was where the per-commit binaries live (`target/bins/<sha12>/nikaia`). The third was how `perfgate` picks its binaries and that `--only` still runs the build lines.
3. Checks run:
   - `perfgate --only check.gate`, then `--only brc.nikaia,check.gate,check.chain`: both useful, and together they settled it.
   - Callgrind of `check --bounds scripts/gate.nika` on three saved binaries: confirmed no commit moves the count, but it was redundant once perfgate was green.
   - No cargo, clippy or pre-push, since nothing changed.
4. The change that would have saved the most: make the brief say "for a perf-only red, rerun the named `perfgate --only ...` line at HEAD first; green means a stale-binary run, so report done with no commit". Better still, the driver should print the sha of the binary it counted.
5. The issue and input lacked:
   - `rules-gap`: the red's perf line does not say which commit or binary was counted.
   - `knowledge: Scripts | a perf-only red can come from a stale binary. Rerun the exact `perfgate --only` line at HEAD before bisecting.`
6. Fact: Scripts | `perfgate` rows of the driver's short check can be red from a compiler older than HEAD. A rerun at HEAD with the same `--only` list takes about 25 s and shows it; `check.chain` moving from +0.00 to -8 % was the tell.
   Fact: Core | the QA input is at `docs/briefs/quick/qa-input.txt` in the quick lane, not `docs/briefs/priority/`.
7. Fact: none (I worked in the perf gate but the brief named no topic section). Figures, 2026-12-21, HEAD 5d8498a57, fast build:
   - `check --bounds scripts/gate.nika` is about 814.9M callgrind instructions on `c12a7d6`, `a199757` and `5d8498a`.
   - Perf profile: `check.gate` 1029687024, `check.chain` 547639071, `brc.nikaia` 16475234.
