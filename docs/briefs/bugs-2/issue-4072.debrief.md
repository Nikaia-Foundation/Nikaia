1. **Cost:** build cycles and waiting. I ran three cycles where two would have done: I built the lambda fix before reading how an `if` gets its type. I also lost time to a `pgrep -f` wait loop that matched its own shell, and later ran a cycle that may have overlapped another. Pre-push's `expectations` step (1100 tests) took over 10 minutes.
2. **Looked up:** the fix commit of #3540 (755456b9f1) and its test; where a lambda's result type is decided (`check_core_lambda_leave`); where an `if` or `match` gets its type (`check_core_flow_else`, `check_core_flow_match`); ADR-276 D20 and ADR-never-v1 D4.
3. **Checks:** the probe matrix on the old and new binary, 12 `nikaia test --both-settings` filters, 331 `it` tests, clippy, the `lower-std` fixpoint and pre-push. Wasted: the first clippy run (`head` cut off its result), the `leaves` filter (nearly all inside `leave`), and the extra cycle.
4. **One change:** the driver runs an issue's probe on HEAD before starting a builder, and puts the result and any fixing commit in the brief. This probe already passed.
5. **Issue:**
   - `wrong I13`: the defect was already fixed under #3540, and the issue did not record it.
   - `knowledge: Probes | A Found from an older run may duplicate one filed by a sibling run, so search git log for the warning's text first.`
6. **Traps:**
   - Fact: Core | A wait loop `while pgrep -f 'nikaia lower-std'` matches its own shell and may never end; use `tail --pid=PID -f /dev/null`.
   - Fact: Core | Killing a cycle script leaves its `lower-std` running as an orphan; find it by PID and stop it before starting the next cycle.
   - Fact: Probes | A test that must print no warning needs an empty `.stderr` beside its `.stdout`, as its sibling tests have.
   - Fact: Lowering and lower-std | `exits` and `leaves` in `check_shapes.nika` do not look into an `if` or `match`; ask whether the checked type is `Ty::Never`.
7. **Work area:**
   - Fact: Lambda results | `check_core_lambda_leave` in `check_core_leaves.nika` joins a lambda's or task's `return`s with its tail, and `check_core_lambda_some_at_plain_ends` marks the `Some` ends.
   - Fact: Lambda results | Still failing at ee323400 (2026-12-24): a `let`-bound `fn { return 1 }` is NK1245, and an open number beside `return null` in `filter_map` is NK1343.
   - Fact: Lambda results | Measure with `nikaia test --both-settings --filter lambda` in `tests/compiler`: 112 passed on 2026-12-24, on the tree committed as 3d7a27b0.
