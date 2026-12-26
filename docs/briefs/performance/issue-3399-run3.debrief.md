1. **Most cost:** callgrind (about 65 minutes per phase) and five build cycles of 5–21 minutes, slowed by my running callgrind, package tests and A/B timings at once. My `pkill -f callgrind` was refused without my noticing, so two valgrinds ran side by side. Two NK1343 defects cost two of the cycles.
2. **Looked up:** which parts of the timeout patch `develop` already had (#4565 had built the goalless part), and how the user walk cache affects a "cold" run.
3. **Checks:** useful were the shape matrix, the new tests, logic's 192 tests, `check --locked` and the A/B with a fresh cache. Wasted were a 10-minute `expectations` run on a partial stage (red only on the digest), an alethe run spoiled by my own edit, two timings under overload and one killed callgrind. Clippy was not repeated after the last edits, and pre-push `warnings` was cut off at 200 s.
4. **One change:** the brief should state the run's time limit and hand over a baseline profile of HEAD, so callgrind is needed only once, at the end.
5. **The issue lacked:**
   - `wrong I7`: the listed costs were out of date; the largest was the cheap tier, `proofs_cheap`, 264 G of 660 G Ir.
   - `broke I5`: the probe is not cold without a fresh `XDG_CACHE_HOME`.
   - `rules-gap`: no rule asks that a kept patch be checked against `develop` before it is handed on.
6. **Traps:**
   - `Fact: Measuring | A cold lower-std needs a fresh XDG_CACHE_HOME besides the salt, else ~/.cache/nikaia/walks hands back kept walks (logic's ledger panics 25.6 s, not cold).`
   - `Fact: Core | pkill -f with a pattern that also matches the Claude CLI's command line is refused and kills nothing, so stop your runs by PID and check that they ended.`
   - `Fact: Lowering and lower-std | A partial stage turns pre-push's lowered-digest and lowered_digest_names_its_set red; commit.nika writes the right digest when lowered.rs is staged under Partial:.`
7. **Next builder:**
   - `Fact: Ledger and bounds proofs | logic's ledger panics, cold lower-std: 660.3 G Ir at d07daa782, at most 497.8 G at 42fa814b (callgrind, 2026-12-24); 66b1d9fd is not counted.`
   - `Fact: Ledger and bounds proofs | Left at 42fa814b (2026-12-24, inclusive, rows nest): proofs_cheap 127.5 G, of it lg_check 91.0 G; proofs_normal 54.9 G; sha256 39.0 G; sv_cnf_euf 20.9 G, which 66b1d9fd cuts by an uncounted amount.`
   - `Fact: Ledger and bounds proofs | Cheap answers are shared through ProofsBook.cheap, named and judged (proofs_answers.nika); NIKAIA_BOUNDS_COUNT's book.cheap.solved KEY showed 114,207 solves of 113,921 questions on logic (2026-12-24, 66b1d9fd's build), so the next gain is the cost of one solve; std's phase has no profile.`
