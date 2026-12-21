1. **What cost the most:** deciding whether the NK1105 refusal is a defect or a gap (kind 3 or kind 2). That meant grepping for the message text, which the compiler builds from pieces, then reading `check_core_stmt.nika`, ADR-views-v5 D5 and D18, and Part I 6.5. It took about 12 turns.
2. **What I looked up that the brief could have given:**
   - the views ADR rules on `let mut` over a place (D18 writes back into the place);
   - that `LgSexp` is a plain owned enum, so `clone()` copies the whole tree;
   - that `scripts/probe.nika` takes only a path under the working directory.
3. **Checks run and wasted:**
   - Run: the binary-age check; nine probes of loop shapes; `nikaia lower` on two probes; ADR and spec greps.
   - Wasted: the first probe call, which pointed at the scratchpad; the `syntax.nika -- view` and `-- "ref binding"` lookups (nothing useful); several greps for the NK1105 text.
4. **One change that would have saved the most:** issues that order a loop over a recursive data structure should carry the probe of that loop shape (re-pointing a view along the structure), run before filing.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue that prescribes a code shape (a loop instead of recursion) to show that shape compiles in Nikaia today.
   - `knowledge: Checker and views | a view local cannot be re-pointed at a list element (`cur = items[k]` is NK1105), so a loop cannot walk a borrowed tree.`
6. **Traps for the next builder:**
   - Fact: Core | `scripts/probe.nika --file` refuses a path outside the working directory, so put probe files under `target/<brief>/`, not the scratchpad.
   - Fact: Checker and views | `let mut cur = xs[0]; cur = xs[1]` over a `ref Vec[Vec[String]]` passes the checker and reaches rustc as `cur = *(&xs[1])` (NK1343), as of 2026-12-21 at 504c7aa55.
   - Fact: Checker and views | re-pointing a view local at another `ref` parameter (`cur = t`) compiles to a Rust re-point, but re-pointing it at an element is refused (2026-12-21, 504c7aa55).
7. **Work area: the SMT-LIB reader (Solver):**
   - Fact: Solver | `let` is read recursively in two places, `let_term` in `packages/logic/src/sv_smtlib.nika` (line 843) and `let_value` in `sv_bv_eval.nika` (line 371), which checks a sat model by words; both run under the same `sv_nesting_limit()` of 1 200, so a fix must cover both (read 2026-12-21, 504c7aa55).
   - Fact: Solver | `LgSexp` (`logic_smtlib.nika:140`) is `Atom(String) | List(Vec[LgSexp])` with no sharing, so cloning a `let` body copies the whole subtree under it.
