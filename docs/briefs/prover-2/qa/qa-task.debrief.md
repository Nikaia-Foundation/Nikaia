1. **Most cost:** waiting on compiler builds: one full build of the baseline compiler (about 5 min), then about eight incremental ones (3–6 min each) to bisect, plus two background commands restarted or waited out.
2. **Looked up:** that the work gate adds a file's repeats over every ledger directory, and that it needs both more than 25 % and more than 1000 to go red. The baseline commit `75984b2231`'s message and `scripts/workgate.nika`'s header say so; the brief could have pointed there.
3. **Checks:** useful were the per-build work log of `packages/logic` and the bisect. Wasted: running HEAD's binary only on HEAD's sources before comparing compilers, and the first `m.sh` pass on a merge commit that did not compile and silently re-measured the old binary.
4. **One change:** the QA brief for a red work gate should give the recipe: one `build` of `packages/logic` with `NIKAIA_WORK_LOG` under the baseline's compiler and under HEAD's, then bisect on per-build asks, not on the summed log.
5. **QA input:**
   - `rules-gap`: `suite.log` kept only the tail of the gate's output, so the rows marked `over` and their figures were missing and I had to re-run the gate on `target/drive-work.log`.
   - `knowledge: Ledger and bounds proofs | A work-gate row can sit just under the limit since an earlier batch, so the commit that tips it is not always the one that added most of its work.`
6. Fact: Core | A measuring loop that rebuilds the compiler must stop when `cargo build` fails, or it measures the previous binary and reports it under the new commit.
6. Fact: Core | `git archive` sets file times to the commit's time, so unpack changed files with `tar -m` or cargo will not rebuild them.
7. Fact: Ledger and bounds proofs | One cold `nikaia build` of `packages/logic` with `NIKAIA_WORK_LOG` takes about 65 s on 4 cores and gives the per-build walks and asks (2026-12-24, `5ae7d964d6`).
7. Fact: Ledger and bounds proofs | `4b46b49867` raised `sv_fast.nika`'s asks per build from 1647 to 2508, `sv_row` 1878 to 2011, `sv_pre` 1712 to 1816 and `sv_num` 1322 to 1360, against its predecessor in the bisect, `f6a8b16307` (2026-12-24).
7. Fact: Ledger and bounds proofs | HEAD's per-build asks are `sv_fast` 2540, `sv_num` 1381, `sv_pre` 1829 and `sv_row` 2017; walks are about the same as with `75984b2231`'s compiler (2026-12-24, `5ae7d964d6`).
