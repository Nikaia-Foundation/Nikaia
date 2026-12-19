1. **Most time went to waiting.**
   - There were four build cycles (`lower-std` + build + `lower-std`) and three full measurements, each `lower-std --bounds --asserts` about 5 min.
   - One `check --bounds --bounds-trace` on a compiler file hit its 10-minute timeout. That one trace cost as much as the whole measurement.
   - My `pgrep` wait loops matched their own command lines and burned two 10-minute timeouts.
   - Two cycles were for reasons I added after the first measurement (field index, from-end), and one for the unproved `depth + 1` in my own code.
2. **What I looked up:**
   - The AST variant names (`Cast`, `Coalesce`, the `MatchArm` pattern) and `frame_pattern_names`, to find pattern bindings.
   - The ADR decision numbers for each reason (ADR-361 D5, ADR-369 D4, prover-found-facts D3/D4/D8).
   - That `--bounds-trace` takes only one FILE:LINE.
   - That the reasons live in `bounds_report.nika`'s `blocked_*` callers.
3. **Checks:**
   - Useful: clippy, pre-push, fmt, the new test in both settings, the fails-before run on `$NIKAIA_OLD`, the bless of the 75 tests, and diffing the before/after reports with reasons stripped.
   - Wasted: the 10-minute `check` trace on a compiler file, the self-matching wait loops, and the `logic_lia:1105` trace (the awk filter lost its goal line).
4. **One change:** the brief should say "`--bounds-trace` costs a whole walk per line (5–10 min on the compiler package); sort the sample by reading bindings and trace one site per group". It should also give a bless recipe for every test quoting a reason.
5. **What the issue lacked:**
   - `wrong I7`: it says to run `--bounds-trace` on 40 rows, which is infeasible at that cost per trace. Also, step 2's "`lowered.rs` byte-identical apart from the reason texts" cannot hold for new classification code.
   - `rules-gap`: no rule asks an issue that changes a reason text to list the tests whose `.bounds` quote it (75 here).
6. **Traps the next builder will meet:**
   - Fact: Prover | `check --bounds --bounds-trace LINE` on a `crates/nikaia-std/src/compiler/*.nika` file walks the whole package (over 10 min); trace compiler sites with `lower-std --bounds --bounds-trace F.nika:LINE` (about 5 min), one site per run.
   - Fact: Core | a wait loop `while pgrep -f PATTERN` run through `bash -c` matches its own command line and never ends; wait with `tail --pid=PID -f /dev/null` on one pid.
   - Fact: Prover | new arithmetic in `bounds_reasons.nika` shows as checked rows in `lower-std --bounds`; run `nikaia check --bounds bounds_reasons.nika` before the cycle (it takes seconds).
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | reasons are chosen in `bounds_reasons.nika`: `blocked_index`, `blocked_operation`, `from_binding`, then `binding_lacks` (#3284); the old catch-all text is `unbounded()`.
   - Fact: Ledger and bounds proofs | measure with `nikaia lower-std --bounds --asserts > R` (4m44s, about 8,600 lines) and `nikaia check --bounds packages/logic/src/sv_sat.nika` (48 s), then `grep -c 'no fact bounds' R`.
   - Fact: Ledger and bounds proofs | the catch-all went 575→55 (compiler) and 276→33 (logic), 2026-12-05, dc90cc5e→ed9984cc. The largest named groups are pattern-bound names 177, fixed index 199, call result 142, a name a loop sets to other than a step 105.
