1. **Most time:** the build cycle (old binary's `lower-std`, build, new `lower-std`), about 10 minutes, then about 5 minutes of `--filter number` tests. Reading code took few turns, since `numbers_typed_by_their_uses` and the `CheckOpenNumber` fields were quick to find with grep.
2. **Looked up:** where `held` (the chosen `i32`/`i64`) is decided, `check_numbers3.nika` around line 135, and what `written`, `given` and `derived` mean (`check_flow.nika`). The issue named only `open_number_cast` in `check_numbers4.nika`, which turned out not to be the cause.
3. **Checks run:** the issue's probe on `$NIKAIA_OLD`, three variant probes, the cycle, an extra `lower-std` to check the fixpoint, pre-push, `nikaia test --filter number` (48 passed), and the commit dry run. Wasted: one probe through `scripts/probe.nika` with a `use` line inside the snippet, which it refuses ("`use` is a reserved word"). The fixpoint `lower-std` was also redundant, since the cycle's `git status` already showed it.
4. **Change that saves most:** when the binary predates HEAD, the brief should say to probe with `$NIKAIA_OLD` directly; that saves deciding whether to build first.
5. **What the issue lacked:**
   - wrong I7: the suspected `open_number_cast` setting `typed` only makes the type get written; the real cause is that the choice of `held` ignored the literals in `written`.
   - rules-gap: the issue said nothing about the neighbouring shape (an operand with a written `i32` type) that fails the same way; a rule asking issues to note neighbour shapes on the old binary would have flagged it.
6. **Traps the next builder will meet:**
   - Fact: Probes | `scripts/probe.nika` refuses a `use` line inside the snippet ("`use` is a reserved word"); probe a program that needs `use` as a file with `--file F.nika`, or with `nikaia run` in the scratchpad.
   - Fact: Probes | `for _ in cli::args()` runs once even with no arguments (argv[0] is counted), so a probe's expected output must include that one turn.
7. **Work area (open numbers in the checker):**
   - Fact: Open numbers | `numbers_typed_by_their_uses` in `check_numbers3.nika` chooses an open integer's type (`held`) from `asks`, `given`, `shifted` and, since 1539c82f (2026-11-29), the literals in `written`; `typed`/`decided` only control whether the type gets written into the Rust.
   - Fact: Open numbers | No check compares an operation's literal with the other operand's integer type (2026-11-29, 1539c82f): `let x: i32 = 5; x % 2147483648` reaches rustc as NK1343.
