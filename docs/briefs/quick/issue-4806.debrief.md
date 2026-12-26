1. **Cost:** the build cycles. There were six, two of them wasted: one on lowered Rust that did not compile (the `match m.get(k)` defect), one because `target/fast` came from my faulty first attempt and could not lower its own repair. Next were the test programs, where three unrelated defects had to be isolated.
2. **Looked up:** how a read's binding is recorded (`CheckFacts::declared`, `CheckRead.binding`), who consumes `handed`, `gives` and `written_at`, and which reads hand out a reference (`std_gets`, `list_ends`, `copied_walks`). *Checker and views* was named in the issue but was not in my prompt.
3. **Checks:** probe matrices on the old and new binary, filtered `nikaia test` sets (268, 704 and 1224 programs), clippy, the fixpoint, and pre-push five times. Wasted: one probe run and one test run on a stale binary after a failed build, and one pre-push while my own new test was still red.
4. **One change:** the cycle command in `builder.md` should stop when `cargo build` fails, and say to restart `lower-std` from `$NIKAIA_OLD` after a faulty compiler was built.
5. **Issue:**
   - `wrong I7`: `hands_over_in` only walks to the tail; the name is looked up again after its block ended, in `hands_over_read_at`, through `taken` and `frame_of`.
   - `knowledge: Checker and views | CheckFacts::declared holds the binding id each name read resolved to, so code that runs after a scope has closed compares ids and never looks the name up again.`
6. **Traps:**
   - `Fact: Lowering | After a build from a wrong lowering fix, start the next lower-std from $NIKAIA_OLD, since target/fast/nikaia lowers other files (packages/logic too) wrongly.`
   - `Fact: Tests and the gate | nikaia test --known moves every known defect that passes, also ones fixed by others; check git status and move back what is not yours.`
7. **Work area:**
   - `Fact: Checker and views | Hand-overs: hands_over_read_at (check_arm_leaves.nika) records them, first_read_after and a_part_left_out (check_takes.nika) judge them, what_a_loop_does (check_state.nika) handles loops.`
   - `Fact: Checker and views | keeps_handed_as in keeps.nika has no arm for a match, an if or a block, while reached_of has them (read 2026-12-24, at 71c183b66c).`
   - `Fact: Checker and views | A cycle after a change to two check_*.nika files took 5m28s wall although its build failed (2026-12-24, on 965874e9c0 plus uncommitted edits).`
