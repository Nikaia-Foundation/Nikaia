1. **Most cost:** my first version of the test. A `let n = names.len()` beside the task never reaches the method check, because a statement with no call becomes `NotAnOperation` first. So that test passed on the old binary and proved nothing, which cost two turns. The wait for the cold `lower-std` and build cycle took the most time.
2. **Looked up:** how the checker types a receiver (`state.lookup` gives `Ty::Named.name`, the same pattern as `check_walks_resource_door`), how ledger keys are formed (`f"{owner}::{name}"`, as in `check_core_method`), and that `names_in` lives in `names.nika`. A pointer to `check_walks_resource_door` as the model for a typed receiver would have saved about four reads.
3. **Checks run:** the issue's probe, the old binary's `lower-std`, the build, the new binary's `lower-std`, a fixpoint build (a no-op), a bless of five tests, `--both-settings --filter async_`, the fails-before run, clippy, the `contracts::order::` unit tests and pre-push.
   - **Wasted:** the unit-test filter matched 0 tests, and the first fails-before run was against a test with no `.stderr`, so warnings went unchecked and it passed for nothing.
4. **One change:** add a line to builder.md: "a test of a warning needs a `.stderr` file (`--bless` writes one only if an empty file exists)".
5. **What the issue lacked:**
   - `rules-gap`: the issue did not name the tests that recorded the false warning (four `.stderr` files), which a fix has to re-record.
   - `knowledge: Probes | NK2127's method rule applies only to a statement that also performs a call (println), since one with no call is NotAnOperation before the methods are read.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test --bless` writes no `.stderr` for a program test that has none, and warnings go unchecked then; create an empty `.stderr` first, then bless.
   - Fact: Probes | A probe of NK2127 on a method needs a statement with a real call (`println(f"{v.len()}")`); `let n = v.len()` draws no warning on any binary.
   - Fact: Lowering and lower-std | The order walk (`order.nika`) has no types; type facts reach it only as arguments from `check_walks.nika`, which has `CheckState` (`state.lookup`).
7. **Next builder in this area:**
   - Fact: none (no topic section was named; the area is `order.nika` and `check_walks.nika`, no figures measured).
