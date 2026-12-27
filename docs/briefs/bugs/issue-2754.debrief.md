1. **Most turns:** the build cycles (`lower-std`, build, `lower-std`), one per attempt. One cycle went entirely on the wrong closure syntax (`|x|` instead of `fn(x) { .. }`). A second went on putting the copy-tuple fix at the call site (`copied_args`) before I moved it to the `for` head, where both walk forms are handled.
2. **Looked up:**
   - how a tuple binding counts as lent: `lent_here`, `a_tuple_a_walk_lends` and `walk_lent_tuples`, set in `check_core_stmt.nika` around line 2880;
   - the existing kept-view checks in `check_arm_leaves.nika`;
   - that `copied_view_bindings` makes the emitter write `let x = *x;`;
   - that a test file is run with `nikaia test --filter`, not with `nikaia run FILE`.
3. **Checks run:**
   - the probe matrix on the old binary and on HEAD;
   - the three new tests, under both settings;
   - the test groups tuple, loop, walk and copy (cop);
   - clippy, pre-push and the fixpoint md5 sums.

   Wasted: the first tuple run before the second fix (rerun after it anyway), and the `nikaia run` of a test file on the old binary.
4. **One change:** builder-facts *Core* should give the closure syntax of the compiler's `.nika` (`.all(fn(p) { .. })`) and say that `nikaia run` refuses a test program.
5. **What the issue lacked:**
   - `rules-gap`: the issue named only the shape with a String part. The tuple whose parts all copy (NK1343 on develop) and the destructuring `let (a, b)` form are two more shapes; no rule asks an issue to list a defect's other forms before a cause is traced.
   - `knowledge: Lowering | a tuple has no view form (as_a_view leaves Ty::Tuple), so whether a tuple binding is lent is tracked separately by CheckLocal.lent and flow.walk_lent_tuples.`
6. Fact: Core | Closures in compiler `.nika` are written `fn(x) { body }`; `|x| ..` is a parse error that only the next `lower-std` reports.

   Fact: Lowering | A change to how `for` binds what it walks re-lowers the compiler's own loops, so expect many changed `lowered/*.rs` files; check each hunk is only the intended line (here `let t = *t;`).

   Fact: Core | A file in `tests/compiler/tests/` runs only through `nikaia test --project tests/compiler --filter NAME`; `nikaia run FILE` refuses it as not the entry point.
7. Fact: none
