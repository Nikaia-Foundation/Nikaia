1. **Most cost:** working out how a kept function value meets each kind of parameter (pausing, throwing, type variable, `std` step, method). Each has its own path in the checker and emitter, and `xs.iter().map(f)` and method receivers each cost another build cycle. After that, the reruns for two one-time failures.
2. **Looked up:** which of the many `check_core_*`/`emit_core_*` files carry a wanted type to a value; that the emitter keys a method call's facts by the receiver; that `throws(f)` marks the parameter as able to throw. I name no missing ADR: my context was compacted, so I can't list those lookups reliably.
3. **Checks:** build, `lower-std` fixpoint, clippy, pre-push, `nikaia test --known`, 14 filters in both settings. Little gain: broad filters such as `field` (346) and `iter` (232). Partly wasted: cold and loaded reruns of the two `the settings disagree` failures, because I had filtered out their explanation. They never recurred, and the cause is still unknown.
4. **One change:** builder.md should say to write test output whole to a file and filter only the view. For this brief, a matrix of value form × parameter kind would have saved the most.
5. **Issue:**
   - `rules-gap`: no list of the other places a function value can go (`??`, last expression, `return`, field, assignment, method argument, `std` step); I found these by probing.
   - `knowledge: Core | #4913 already passed since 5da47e2dda, so probe every issue of a combined order on HEAD before planning.`
6. **Traps:**
   - `Fact: Lowering | The emitter looks up a method call's facts by the id of its receiver, not of the call, so a checker fact keyed by the call is never found.`
   - `Fact: Core | Write nikaia test output to a file before filtering it: a "the settings disagree" failure prints its difference outside the FAILED lines.`
7. **Same work area:**
   - `Fact: Function values | Start in check_core_leaves.nika (arms), check_core_args.nika (check_core_args_other), emit_core_args.nika and keeps.nika (a9bffe3376, 2026-12-25).`
   - `Fact: Function values | Measure with nikaia test --both-settings --project tests/compiler --filter kept (179 passed), function_ (140) and lambda (108), 2026-12-25, a9bffe3376.`
   - `Fact: Function values | Six shapes still draw NK1343 at a9bffe3376 (2026-12-25); their probes are the Found lines of issue-4910.md.report.md.`
