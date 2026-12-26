1. **Most time:** the one build cycle (lower-std with the old binary, build, lower-std again), about 15 minutes. After that, the related test filters and clippy. Finding the cause took about 10 turns.
2. **Looked up:**
   - `<` and `==` take different paths in `check_core_ops_outcome`: `==` asks `check_crossings_a_type_that_does_not_compare`, the ordering branch asks only `an_operator_needs_a_bound`.
   - Which std types have `orders = true` in `std.contracts`: `time::Duration` and `time::Instant` did not, though they are ordered in Rust.
   - The Part I *`Eq` and `Ord`* paragraph.
   - Whether NK1188 could also cover `<`, since no NK block was reserved.
3. **Checks:**
   - Ran: the probe matrix on the old binary, one cycle, the matrix on the new binary, bless, `--both-settings` on the two new tests, the fails-before run on `$NIKAIA_OLD`, the filters order, compar, sort and time, fmt, clippy and pre-push.
   - Wasted: the first `--bless`, because a test with no `.stderr` file yet is not blessed; and a `--filter` with a regex alternation, which matched nothing.
4. **One change:** a brief that may need a refusal should say whether an existing NK code may be widened or which block to take. Without that I had to choose between being blocked and reusing NK1188.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the `compares`/`totally` walk in check_compare.nika. The real gap was the missing call in check_core_ops.nika's ordering branch, though the walk did need a new strength.
   - `broke I6`: it gave no NK code for the refusal it expects.
   - `knowledge: Core | changing a refusal can make the ledger's absent columns refuse correct programs: Duration and Instant lacked orders = true.`
6. Traps for the next builder:
   - Fact: Probes | `nikaia test --bless` writes no expected file for a test that has none yet; `touch NAME.stderr` first, then bless.
   - Fact: Probes | `nikaia test --filter` takes a plain substring, not a regex: `a|b` matches nothing and still reports success.
   - Fact: Core | a checker refusal that reads a ledger column (`orders`, `compares`) refuses every std type where the column is absent, so grep `std.contracts` for the types tests use before building.
7. Fact: none (no topic section named or worked in).
