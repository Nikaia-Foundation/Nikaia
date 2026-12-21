1. **Most time:** the package-wide `check --bounds` (41 s, about 3250 lines of output) plus one `--bounds-trace` run. The trace held the real answer: the shift rule already proves, and only `l` lacks a bound. Reading `assign`'s seven call sites took the rest. The run was short (about 10 turns).
2. **Looked up:** where `assign` is called and what the arena holds (`attach` 309-312). The brief could have said that `assign` takes literals from the arena and that the arena mixes header words with literals.
3. **Checks run:** the HEAD build (needed, the binary was stale), `check --bounds` on the package, and `--bounds-trace 345`. None were wasted, though the trace's output for the other files of the package was noise.
4. **One change:** the supervisor's comment that orders a build should list the callers of the function whose precondition it relies on (`where.nika -- assign`). One grep would have shown the plan cannot reach its goal before a run was queued.
5. **Issue judged:**
   - `wrong I7`: the comment of 2026-11-22 says an input check makes `assign`'s derived preconditions hold. Four callers pass literals read from the arena, which holds header words too.
   - `broke I7`: that cause was not marked `suspected`, and no settling check was named.
   - `rules-gap`: no rule asks an order that relies on a derived precondition to list every call site and the source of its argument.
6. Fact: Prover | A derived precondition (ADR-prover-found-facts-v1 D11) holds only when every caller proves it, so a bound wanted at a private method's entry needs every call site's argument traced to its source first (`grep -n 'NAME(' packages/P/src/*.nika`).
   Fact: Prover | `check --bounds --bounds-trace LINE FILE` traces that line in every file of the package, so read only the block under the `--- FILE` header you asked for.
7. Fact: Ledger and bounds proofs | `nikaia check --bounds packages/logic/src/sv_sat.nika` takes 41 s; on 2026-12-06 at 2f89a6546, sv_sat proves 91 of 159 indexes and 82 of 132 operations.
   Fact: Ledger and bounds proofs | In sv_sat, the arena (`attach`) stores size, `glue<<2|flag` and the log id before each clause's literals, so its elements carry no element bound, and every literal read from it (`watch_blocker`, `propagate`'s `first`, `analyze`'s lits) stays unbounded until the literals get a list of their own.
