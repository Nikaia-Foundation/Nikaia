1. **Most cost:** reading code to judge whether #4140's record of solver questions could serve as a fact program. That meant `bounds_rounds_settled`, `bounding_returns_found` and the return counters in `bounds_walk.nika`. It was cheap overall: about 12 turns, no build. A first probe was wasted because item 1's `requires` snippet does not parse.
2. **Looked up:** ADR-prover-graph-v1 D1–D4 (lines 77–150), the #4140 diff (`BoundsAsk`, `bounding_put`, `bounding_answer`), and where returns are computed (`bounds_walk.nika` 18184–18589 and 19253–19286). The brief could have given these as line ranges.
3. **Checks:** a dependency check with `git log --grep`, which was useful. The `where.nika --outline` grep was useful. The item-1 probe, run once failing on `requires` and once in the `assert` form, showed the site already proves on today's compiler. I never ran a check that settles my main claim, that recorded questions cannot be re-run with new port values. It comes from reading the code only, so the supervisor should treat it as a hypothesis.
4. **Change that would have saved most:** a pre-run gate. A run should not start on an issue whose earlier runs ended blocked or partial on "more than one run" until the issue has been split again. This was the seventh run, and runs 3–6 were already blocked or partial.
5. **What the issue lacked:**
   - `broke I5`: item 1's test uses `requires`, which does not parse. In the `assert` form the site is already proved today, so the test cannot fail before the change.
   - `rules-gap`: items 1–3 assume the walk's outputs come from solver questions. They come from interval and list-end arithmetic over twelve `BoundsReturns` kinds plus the field ranges, and the issue names no design for turning those into ports.
   - `rules-gap`: an issue that earlier runs measured as more than one run should be split before it is queued again.
6. **Traps the next builder will meet:**
   - `Fact: Ledger and bounds proofs | the ask record (BoundsWalk.asked, #4140) holds only solver questions; a body's return and field bounds are computed by the walk's Range and end-list arithmetic outside it.`
   - `Fact: Prover | `requires` is not Nikaia syntax; write a probe's precondition as `assert(0 <= n && n < 8)` at the top of the body.`
7. **First needs in this work area:**
   - `Fact: Ledger and bounds proofs | return outputs: bounding_returns_round bounds_walk.nika:18184-18589, bounding_returns_found :19253, BoundsReturns kinds counted in bounding_returns_count :18664; field rounds bounds_rounds_settled :893-994 (2026-12-19, 94f0ab20f).`
   - `Fact: Ledger and bounds proofs | a function returning n*2 under assert(0<=n<8), indexing Array[i64,16] with its result, is proved by check --bounds today (2026-12-19, 94f0ab20f, issue-4041 run 7).`
