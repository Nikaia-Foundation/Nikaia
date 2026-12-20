1. **Most cost:** one `check --bounds packages/logic/src/sv_sat.nika` run, which checks the whole `logic` package (76 s, 3353 lines), then matching the issue's old line numbers to today's lines. Overall the run was short, about 12 tool calls.
2. **Looked up:** what #3420 decided. The prompt only said it was closed, so I read its commit (2bb9b4c01) to learn that option (b) leaves the 11 literal sites checked on purpose. A one-line outcome next to each dependency in the brief would have saved that.
3. **Checks run:** the stale-binary check, one `check --bounds`, the three `.bounds` tests from the earlier runs, and the disk check. None was wasted. The three tests only confirmed that earlier work still passes, and they were cheap.
4. **Change that would save the most:** when an issue's last dependency is a decision issue, have the driver inline that decision's outcome (its closing commit's subject) into the brief. The run is then a short "confirm the sites and close" job.
5. **What the issue lacked:**
   - `broke I9`: its "Done when" doesn't cover the outcome #3420 then chose (the literal sites stay checked), so whether the issue is done had to be argued.
   - `wrong I1`: its line numbers are stale. The #3420 header comment moved every site by 5 lines (345 is now 350).
   - `rules-gap`: no rule says what happens to an issue whose remaining work a decision has dropped. Nobody closes it, because a run that commits nothing can't write `Fixes #N`.
6. Fact: Core | A run that finds nothing left to build cannot close its issue, since no commit can carry `Fixes #N`; ask for a manual close in a `Comment: #N` line.
7. Fact: Prover | `target/fast/nikaia check --bounds packages/logic/src/sv_sat.nika` checks the whole `logic` package in 76 s wall (2026-12-12, 09d7e93fb); sv_sat's own section is the first `---` block.
   Fact: Prover | sv_sat.nika at 09d7e93fb (2026-12-12): 159 indexes, 94 proved, 132 operations, 82 proved, with every index in `heap_up`/`heap_down` proved.
   Fact: Prover | The literal indexes in `assign`, `assign_unit` and `heap_insert`'s caller (sv_sat 350-352, 366, 374, 575-578) stay checked by #3420's option (b), a literal read from a mixed arena, so they are not open work.
