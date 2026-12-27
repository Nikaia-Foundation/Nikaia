1. **What cost the most:** two build cycles of about 15 minutes each. My first version made plain loops 4x more expensive (N=8: 28 → 114 walks), and I only found out after a full build. I should have written down the plain `s += x` shape before the first cycle and checked it on the first draft. A smaller cost: the 22k-line `nikaia.proofs` rewrite only showed up after the commit, and checking it took one more look.
2. **What I looked up:** what "walks" counts (`walk.walks += 1` in `bounding_stmts`), and what `BoundsMark`/`bounding_back` restore. I also had to learn how a program test sets an env var (`process::run(...; env: [...])`).
3. **Checks run:**
   - Useful: the probe matrix on old and new binaries, the fails-before run on `$NIKAIA_OLD`, the `--bounds` diff of `a_check_past_three_loops`, the 178 tests matching loop/invariant/through/past, clippy, pre-push.
   - Wasted: the first build cycle, and the `--bounds` diff from the repo root, which pulled in all of `tests/compiler/src`.
4. **One change:** builder.md should say that a prover-cost change probes the shape that must stay cheap (the linear one), not only the shape that must get cheaper.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause was `bounding_for`; the real one is `bounding_past_loop`, which walks the rest twice and each walk recurses into the next loop.
   - `broke I5`: "should grow linearly (#2885)" cites a fix that cached solver questions; it never promised linear walks, and ADR-361 D10's double walk makes square growth the least the current design allows.
   - `knowledge: Ledger and bounds proofs | nikaia.proofs is rewritten to exactly the questions the new prover asks, so a cost fix can shrink it by thousands of lines without changing any decision.`
6. Traps for the next builder:
   - `Fact: Ledger and bounds proofs | A bounds-walk change rewrites crates/nikaia-std/src/compiler/nikaia.proofs (here 91553 → 82288 lines); it is legitimate when a second lower-std leaves it byte-identical and no other lowered file changes.`
   - `Fact: Core | A program test can pin prover work by running `check` with `env: [("NIKAIA_WORK_LOG", path)]` and comparing ratios (walks at 2N against N), not exact figures.`
7. For the next builder in Ledger and bounds proofs:
   - `Fact: Ledger and bounds proofs | Measure: N lines of `for x in xs { if x > 0 { s += 1 } }` in `fn sum(xs: Vec[i64]) -> i64`, run `NIKAIA_WORK_LOG=w.log nikaia check f.nika`; walks at N=6/8/12/16 are 215/399/935/1695 (2026-12-02, c29477564), before 345/1401/22521 (b273640f4).`
   - `Fact: Ledger and bounds proofs | Plain `for x in xs { s += x }` walks 15/27/39 at N=4/8/12 (2026-12-02, c29477564); key code is bounding_past_loop and bounding_past_whole in bounds_walk.nika (past_trial, past_skipped).`

Note: after my commit, `tests/compiler/tests/bounds_loops_in_a_row_walk_once.nika` changed on disk, probably another agent's edit. I did not check or touch it; the supervisor should look.
