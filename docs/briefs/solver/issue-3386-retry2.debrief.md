1. **Most time:** I waited on whole-package runs: `check --bounds` on packages/logic took 8.5 minutes cold, then a separate `--asserts` run, plus a re-proving build cycle of 9 minutes. The trace hunt needed about 6 debug rebuilds, because rule-check walks print nothing under `--bounds-trace`. Then I found that packages/logic still answered from its old `nikaia.proofs`.
2. **Looked up:** I read the D19 amendment in ADR-270 (trace adoption and `--search-unproved`), `rules_pair_point`, `bounding_nearest`, `bounding_linked` and `element_links`, the batching in `rules_holding_why`, and how the `perfgate.nika` digest is computed. The brief could have named the D19 ledger step and the 32-fact pick (`most_facts`).
3. **Checks run:**
   - **Useful:** `--asserts` (named the body that breaks the rule), a single-file copy of sv_sat with stub types (40 s instead of 8.5 min), env-gated `eprintln!` in the lowered files, the old-vs-new diff of all 259 `.bounds` tests, the three digests, and callgrind on the gate.
   - **Wasted:** the first 8.5-minute trace of line 916, `--bounds-trace` on lines 911 to 917 (rule-check walks are not traced), and `ledgers --refresh`, which changed nothing.
4. **One change:** builder.md should say that after a bounds-walk change that proves more, a package's committed `nikaia.proofs` keeps the old answers. A builder must run `nikaia build --search-unproved` in that package and commit the result; `ledgers.nika --check` and `--refresh` both report the ledger as current.
5. **What the issue lacked:**
   - `wrong I7`: the comment suspected a method exit or a local's call in `rules_holding`; the rule was lost at one write in `heap_insert`, because the 32-fact pick dropped its derived claim.
   - `rules-gap`: no rule asks an issue whose Done when names a package site to say that the package's ledger must be searched again.
   - `knowledge: Prover | Rule-check walks print no rows under --bounds-trace, and rules_pair_holds and rules_pair_lose fail without a goal row, so a losing write is found only with eprintln! in the lowered bounds_rules.rs.`
6. **Traps:**
   - `Fact: Prover | A package's committed nikaia.proofs pins old bounds answers through trace adoption (ADR-270 D19), so a new proof shows in check --bounds only after nikaia build --search-unproved there; ledgers --check calls it current.`
   - `Fact: Prover | A question takes every fact only up to 32 held (most_facts); past that, bounding_nearest picks by shared names, and a fact on a named element xs[v] shares none with the read xs[][v].`
   - `Fact: Prover | A single-file copy of packages/logic/src/sv_sat.nika (lines 1-1004, stub SvLog, SvBook, SvQuery and sv_log) reproduces its bounds in 40 s instead of minutes.`
7. **For the next builder:**
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/sv_sat.nika: 94/159 indexes proved, line 960 proved, at 6c9cb72e7 (2026-12-07); a cold run took 8.5 min, a warm one 1 min.`
   - `Fact: Ledger and bounds proofs | callgrind of check --bounds scripts/gate.nika: 836,220,103 Ir at 15ac636e0, 836,236,495 Ir at 6c9cb72e7 (2026-12-07); check.* digests unchanged (drive 2702bce14e94c139, gate 64f83717ea051ded, game fa6cc55bd470bb20).`
