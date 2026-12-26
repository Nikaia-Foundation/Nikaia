1. **Cost:** waiting on checks. The whole package test took about 25 min on 4 cores shared with the driver's own checks, the filtered re-run about 10, the package check 6, `warnings.nika` 5, and pre-push 2 to 8 per run. Two rejected loop variants (stored search position, slice iterator) cost a rod build and a measurement each.
2. **Looked up:** which tests carry search counters, that `sv_gates.nika`'s tests build the lists themselves, how to build a rod from a scratch copy, and the prover ADRs (D1, D2, D11).
3. **Checks:** whole package once, touched tests, `solver_regress`, `warnings.nika`, pre-push three times. Wasted: `warnings.nika` on its own (pre-push runs it), and a pre-push whose red `derived` I missed by reading only its last 8 lines, so 487366256f went in with a stale ledger. My broad `fmt src/sv_*.nika` caused that.
4. **One change:** builder.md should say to read pre-push with `grep -E ' (green|red)'`, never `tail`, and pre-push should end with one line naming what is red.
5. **Issue:**
   - `knowledge: Core | A change of the SAT core's search order changes the counters in 12 programs of packages/logic/tests and the 6-into-5 test in sv_sat.nika.`
   - `rules-gap`: step 2 asks for a watch of one word, but the proof log needs the clause's id for hints, so ours takes two.
6. **Traps:**
   - Fact: Core | Run `nikaia fmt` only on files you changed: a glob reformats others, and a ledger written meanwhile records their wrong hashes.
   - Fact: Core | Pre-push prints one green or red line per check and no summary, so grep all of them before committing.
   - Fact: Core | Do not copy the manifest in /root/.cache/nikaia/solver/0: the driver's checks rewrite it to their own tree.
7. **SAT core:**
   - Fact: SAT core | The loop is `sv_propagate`, `sv_scan` and `sv_scan_binaries` in packages/logic/src/sv_sat.nika; binaries are in the arena only between `unfold_binaries` and `rewatch`.
   - Fact: SAT core | Measure with `valgrind --tool=callgrind ROD --stats xor:budget=30000 FILE.cnf`, and divide the loop's Ir by the printed propagations.
   - Fact: SAT core | Loop Ir per propagation is 283 / 239 / 389, kissat 314 / 188 / 500 (bitvector / hardware-verification / termination-analysis, 2026-12-26, 89e7c76e09's `sv_sat.nika` in a scratch copy).
   - Fact: SAT core | Peak memory at 30,000 conflicts is 17.9 / 46.1 / 9.8 MiB, kissat 12.5 / 27.3 / 7.7 (2026-12-26, code of 487366256f; not measured again on 89e7c76e09).
