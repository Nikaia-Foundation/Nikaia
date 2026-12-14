1. **What cost the most:** existing channel tests that send into their own receiver from `main`. D2 (self-send) and D9 (capacity) refuse them, so 18 rewrites and 4 re-blesses fell into this run. Next was tracing two checker bugs: the group-end label pointed into an inlined callee's span, and a `for` over a receiver did not hold it through the loop.
2. **What I looked up that the brief could have handed me:** how `nikaia test` turns `test` blocks into checked fns while `nikaia check` drops them, how to regenerate `tests/specification/EXPECTED.txt` after a spec example, and where the NK27xx rows sit in Part III.
3. **Checks:**
   - Useful: fails-before on `$NIKAIA_OLD` for the 5 refused tests, the touched tests at `--both-settings`, the `tests/language` package (404 passed), the `specification::` filter, clippy, pre-push and the lower-std fixpoint.
   - Wasted: one channel scan run before the `for`-loop fix, which had to be repeated.
4. **One change that would have saved the most:** when a new check can refuse existing programs, the brief should say how to handle them. It should say up front either "existing tests the rule refuses by design are rewritten to keep their point" or "list them, don't rewrite". I had to decide that myself.
5. **What the issue lacked:**
   - `broke I5`: the Done-when asks for a list of refused channel tests but does not say that most existing runtime channel tests self-send in `main` and are refused on purpose by D2.
   - `rules-gap`: the issue does not say whether a `try_send`-only Sender owes data(c). D5/D9 and the spec call `try_send` a way out, but D2 still refuses it.
   - `knowledge: Lowering | a for over a channel::Receiver lowers to .iter() and fails in rustc (NK1343)`.
6. **Traps:**
   - Fact: Core | `nikaia check` drops `test` items, but `nikaia test` checks them as `__nikaia_test_N` fns, so a new whole-program check must be tried under `nikaia test` too.
   - Fact: Lowering | A compiler walk that inlines a callee must save and restore its current-span field around each block, or later labels point into the callee.
   - Fact: Core | A Part II example marked refused is recorded in `tests/specification/EXPECTED.txt`, which must be regenerated in the same commit.
7. **For the next builder in this area (async / wait order):**
   - Fact: Async and channels | The checker is `crates/nikaia-std/src/compiler/wait_order.nika`, called last in `check_program.nika`. Tests are `tests/compiler/tests/a_*wait*|race*|diamond*|crawler*|collector*`. Still missing: D3 indexing, D4 slots and D10 lambda/dyn summaries (commit c70bb3d3, 2026-12-13).
