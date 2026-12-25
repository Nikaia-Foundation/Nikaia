1. Most time: two compiler cycles with their test rounds. The second came from my own slip (NK1229 stopped counting `dsl` words). A test of mine also hung for minutes, because a supervised child restarts forever.
2. Looked up: which helpers walk names and scopes (`names_in`, `check_visit_children`, `names_a_pattern_binds`), what `Expr`/`Stmt` hold, and how `supervisor::run` ends (Part II 12.8).
3. Ran: probes, `nikaia test` filters, `it` filters, clippy twice, pre-push. Wasted: the second clippy run, because I had cut the first one's output at ten lines. The broad test filters ran before the last edit; after it I ran only the new tests, 25 `it` tests and pre-push (1112 expectations).
4. One change: builder.md should say to review your own diff for dropped behaviour before the first build, which would have saved the second cycle.
5. `broke I7`: the cause was right, but its other callers were not run (kept functions, NK2105, NK2501, NK1229), nor its other shapes (loop, pattern, parameter, method name).
   - `knowledge: Probes | supervisor::run returns only when it gives up, so a test's child must throw a type that implements Fatal, and the catch must stand in the caller of the function that runs it.`
6. Traps:
   - `Fact: Probes | nikaia test --bless on a new test with neither .stdout nor .stderr reports FAILED and writes nothing: create an empty .stderr first (2026-12-24, run of #4970).`
   - `Fact: Core | names_in counts every name mentioned, shadowed names and method names included; for what a lambda or task reads from outside, use lambda_names or task_body_names in check_lambdas.nika.`
   - `Fact: Core | A new helper in crates/nikaia-compiler/src needs a name no other file there has (buffers.nika already had task_names): grep "fn NAME" first.`
7. Task and lambda captures (new topic):
   - `Fact: Task and lambda captures | The walk is outside_in_expr / outside_in_block in check_lambdas.nika; its raw flag also counts the words of dsl and asm text, on for tasks and supervisor children, off for kept and run lambdas (2d11465986, 2026-12-25).`
   - `Fact: Task and lambda captures | Tests: nikaia test --filter task (177 programs), async_ (237), lambda (114), kept_ (141), detached (18), counted 2026-12-24 in the run of #4970.`
