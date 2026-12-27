1. **Cost:** four build cycles and two full pre-push runs (the first took 7m45s). Two of the cycles were avoidable: one fixed a false refusal in my first design (`s19`), one a new warning. Reading the checker for the right hook also took many turns, and the session was interrupted once.
2. **Looked up:** `FnContract.borrows`, `facts.method_callees`, the three places a lambda's body is walked, ADR-tether-v1 D3, and the `registry` lane's fixes for the same defect in named functions (#5409, #5467).
3. **Checks:** about 75 probe programs, `--filter lambda` (151) and `--filter temporary` (9), expectations (1262), clippy, fmt, unproved, and the fixpoint. Wasted: the first full pre-push, red on one warning I would have seen by reading `warnings.nika`'s output for my own file, and three `--known` runs over a hand-written `.stderr`.
4. **One change:** `builder.md` should say to run the control programs that must keep working on the old binary before writing a new refusal, and to diff them after the first build.
5. **Issue lacked:**
   - `broke I7`: only the temporary was named; a named local, `??`, `if`, a tuple, `first()`, `collect()` and a lazy walk fail the same way.
   - `rules-gap`: no rule asks a missing-refusal issue for the neighbouring programs that must stay accepted (a dropped result, items from a capture).
   - `knowledge: Lowering and lower-std | A lambda has no caller frame for a keep, so a view of its own local is refused, while a named function's is tethered.`
6. **Traps:**
   - Fact: Probes | A lambda whose result is dropped (`for_each`, `fn(T)` without a result) may end in a view of a temporary, so a check on a lambda's result must ask whether the result is wanted.
   - Fact: Core | `warnings.nika` prints a long list of census entries that could be lowered, so grep its output for your own file instead of reading the tail.
   - Fact: Core | In a hand-written `.stderr`, the gutter is as wide as that finding's line number, and `nikaia test --known` cannot bless it, so copy the text from `--known --details`.
   - Fact: Core | A plain string holding `{ name }` in a compiler `.nika` draws NK1111; write it as `f"..."` with `{{ }}`.
7. **Same area next (lambda results and views):**
   - Fact: Lambda results | Marks are set in `a_made_value_noted` (`check_lambdas.nika`), called from `check_core_expr`, and asked in `a_lambda_hands_back_a_view_of_its_own` from `check_core_args.nika` (two places) and `check_core_ops.nika`.
   - Fact: Lambda results | A grammar fold's lambdas and names bound by a `match` arm are not covered by these marks (630b29acc, 2026-12-26).
   - Fact: Lambda results | `nikaia test --both-settings --filter lambda` in `tests/compiler` is the touched set: 151 passed (630b29acc, 2026-12-26).
