1. **What cost the most:** the issue's probe itself. `check --asserts packages/logic/src/main.nika` took about 3 minutes. Turning its output into an answer took 4 greps (the reason column wording varies), and 2 more to see why `values` was missing.
2. **What I looked up:** which commit since 15d7f8848 fixed it, from a list of about 200 commits that touch `bounds_*`, mostly merges. The issue's own cause line ("facts lost at a return", "rules_holding") matched the subject of the #2786 fix, so the issue could have named #2786 as a possible duplicate. I also had to find the function at sv_simplex.nika:1820 by hand.
3. **Checks run:**
   - Useful: the full `--asserts` run on HEAD; `check --bounds` and `--asserts` on the scratch probe (under a second each); `nikaia test --both-settings --filter` with `--bless`, then without; `pre-push`; the commit dry run.
   - Wasted: one grep with a bad regex.
   - Not run: the fails-before run, since no binary from before the #2786 fix exists.
4. **One change:** when an issue's Found names a HEAD, the driver could put into the brief the list of commits since that HEAD whose `Fixes #N` touch the same files. Checking "is it already fixed?" would then take one step.
5. **What the issue lacked:**
   - `broke I13`: it names no possibly related issue. #2786 ("rules fail at the exits of check/feasible" under the fact cap) was open at the time with the same cause.
   - `wrong I7`: the cause it suspected, a recursive `check` losing facts at a return, was really the 256-fact cap evicting the facts of all 1414 candidates checked at once. It was traced and fixed under #2786.
   - `knowledge: Prover | a field reassigned whole inside its own method (self.values = values) drops it from the rule candidates, with the reason "a body outside its methods may change it"`.
6. Traps for the next builder:
   - `Fact: Prover | check --asserts on packages/logic takes about 3 minutes (2026-12-07, 1519cab14); save it to a file once and grep that, never run it again per question.`
   - `Fact: Probes | a Found filed from an older HEAD is most often settled by a Fixes commit since that HEAD: git log --oneline --ancestry-path OLD..HEAD -- crates/nikaia-std/src/compiler/bounds_*.nika, then grep the subjects for the Found's words.`
   - `Fact: Probes | a fails-before run for a fix that already landed needs a binary from before it, and target/bins keeps only the last three; say so under Tests: instead of half-reverting the lowered file.`
7. For the next builder in Ledger and bounds proofs:
   - `Fact: Ledger and bounds proofs | SvSimplex's equal-length rules among its variable lists (bound_at with upper, lower, touched, row_of, var_col, col_rows, gcd_var_in, col_count) are all found (2026-12-07, HEAD 1519cab14, check --asserts packages/logic/src/main.nika); values is no candidate since big_leave reassigns it whole.`
   - `Fact: Ledger and bounds proofs | test many_lists_grown_together_keep_their_length_rules_through_a_recursive_method: 144 Table rules found, 25/25 indexes proved (2026-12-07, commit 688cf636).`
