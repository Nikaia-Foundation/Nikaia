1. Most of the time went to working out why `check.gate` read +51 %. The baseline and the count turned out to be in different units, and I confirmed that by reading the callgrind file, `summed()` and several old bless commits. Looking for a pre-batch binary to place the 3.6 % on `check.chain` cost a few turns and found nothing.
2. Things the brief could have handed me:
   - how `perfgate` counts, which is `summary:` plus `totals:` (doubled) and `NIKAIA_FRESH_WALKS=1`;
   - that x86 perf was only gated from `d85f3be70` on 2026-12-20, while CI's perf job is arm64 only;
   - which `target/bins/<sha>` binaries exist.
3. Checks: I reproduced the red with `perfgate --only check.gate,check.chain` and ran callgrind on `check --bounds scripts/gate.nika` twice, with and without fresh walks. I also ran `callgrind_annotate` and read the commit messages. The first callgrind run, without `NIKAIA_FRESH_WALKS`, was wasted. The `gh` run listing was marginal.
4. Change: have the QA brief for a red perf row quote the PERF lines as `count / baseline / real-unit note`. Add a line saying that x86 `perf.baseline` rows are doubled by `summed()` and that CI's perf job is arm64 only.
5. Issue/brief gaps:
   - `rules-gap`: the input did not say which unpushed commit moved a perf row, or whether the row was already red on `origin/develop`.
   - `knowledge: Core | A red x86 perf row is not necessarily this batch's: x86 perf joined the short checks on 2026-12-20, so a stale baseline can sit there.`
6. Fact: Scripts | `perfgate.nika` `summed()` counts both the `summary:` and the `totals:` line of each callgrind file, so x86 counts are 2× the real Ir. Compare by dividing by 2, or against the perf-aarch64 count.
   Fact: Core | The report's `Needs:` is the place for a baseline that must be re-recorded, because the never-raise rule forbids a QA agent from blessing it.
7. Fact: Scripts | `perfgate` row run on 2026-12-21 at HEAD `2ebe8188c` with the release binary and `NIKAIA_FRESH_WALKS=1`: `check.gate` is 1,030,985,457 real (2,061,890,928 reported), and `check.chain` is about 560.6M real (1,121,141,156 reported). Command: `target/fast/nikaia run scripts/perfgate.nika -- --only check.gate,check.chain`, about 25 s. The profile of `check.gate` is all `bounding_stmts`.
