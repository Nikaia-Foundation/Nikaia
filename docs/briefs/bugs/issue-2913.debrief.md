1. **What cost the most:** checking the suspected cause. `task::TaskHandle` turned out to be NK1135, and the NK1245 shape no longer reproduced, so I had to find the defects that are actually live: the D40 arity mismatch in `names_fit`, and `join` on a lent handle. A help-text reword after the first fixpoint also cost a full extra lower-std/build cycle.
2. **What I looked up:** ADR-async-v7 D12 (`join` takes self) and D40 (a made handle carries 3 args, a written one 1; `handle_args_fit` in ty.nika), ADR-094 D4 (a `for` lends its elements), and that TaskHandle is a prelude BUILT_IN, not a `std::task` member. I also had to look up the probe syntax for error types (`struct` + `impl Error`, not `error Bad`).
3. **Checks:**
   - Ran: the probe matrix on old and new binaries, two cycles to a stable fixpoint, the two new tests with `--both-settings`, the fails-before runs on the old binary, the handle/join/detach/task/async filters, clippy, fmt and pre-push.
   - Wasted: one test round, because I wrote the `.stderr` by hand ending in "1 type error". An NK2106 refusal's output ends with a blank line instead.
4. **One change:** builder.md should say that `nikaia test --bless` does not create a missing `.stderr`. Write it from `nikaia check FILE > NAME.stderr 2>&1` instead.
5. **What the issue lacked:**
   - `wrong I7`: the bare-name "TaskHandle" match was not the cause, and the `for` form cannot print 10 by ADR-094 D4.
   - `broke I5`: "should print 10" was not checked against the borrow rule; the pop form is the one that prints it.
   - `knowledge: Lowering | a checker-made TaskHandle carries 3 type args (ADR-async-v7 D40), so any arity check comparing it to a written TaskHandle[T] must go through Ty::fits.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr; write it from nikaia check output, and note that NK2xxx ownership refusals end with a blank line, not an "N type error" count.`
   - `Fact: Core | TaskHandle is a prelude built-in; task::TaskHandle is NK1135, so a probe naming it by path tests the wrong thing.`
7. **Work area:** `Fact: none`
