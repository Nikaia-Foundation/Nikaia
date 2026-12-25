1. **What cost the most:** finding where a let-bound lambda gets its type from a use. The issue pointed at `check_core_ops_closure`, but the real gap was in the let path: `check_core_block` calls `check_core_stmt_lambda_by_use`, and when that returns nothing, no error is reported. A name clash with my helper (NK1148) also cost one `lower-std` round.
2. **What I had to look up:** what Part I 5.3 and ADR-lambdas-v2 D5 actually require. I also had to find out that `check_core_stmt_handed_in` only looks at `Expr::Call` arguments, and which visitor reaches which expressions (`check_visit_stmt` and `check_visit_stmt_blocks` against the f-string holes from `host.literal_holes`). The brief could have named these.
3. **Checks:**
   - Useful: the probe matrix on the old binary (s1–s9, m1–m5, c1–c3), one cycle plus the fixpoint, the new test fails on old / passes on new, 8 touched tests run `--both-settings`, clippy and pre-push.
   - Wasted: the `lower-std` round lost to the name clash. Also a `--bless` that silently did nothing because the `.stderr` file didn't exist yet.
4. **One change that would have saved the most:** builder.md should say "grep the file for a new function's name before you add it". The checker files are thousands of lines long, and a clash costs a whole `lower-std` round.
5. **What the issue lacked:**
   - `wrong I7`: it suspected `check_core_ops_closure`. The traced cause is `check_core_block` / `check_core_stmt_lambda_by_use`, which find no use and report nothing.
   - `broke I5`: the issue lists no other shapes. `fn(a) { a }`, a lambda that is only called, a lambda handed to a method, and a lambda put in a struct field each behave differently.
6. Traps the next builder will meet:
   - Fact: Core | `nikaia test --bless` does not create a missing `.stderr`; create an empty file first, then bless.
   - Fact: Lowering | A new helper whose name already exists in the same `.nika` file draws NK1102/NK1148 only at `lower-std`; grep the file for the name before you write it.
   - Fact: Lowering | Write a match arm that does an assignment (`=> x += 1`) in braces; written bare, it risks breaking the parse.
7. For the next builder in this area (checker, lambdas):
   - Fact: Checker lambdas | A let-bound lambda gets its type from its uses through `check_core_stmt_lambda_by_use` and `check_core_stmt_handed_in` in `check_core_stmt.nika`. Only `Expr::Call` arguments count as a use; method calls and struct-literal fields don't, which the two `Found:` lines filed on 2026-12-05 (commit 15c8b007) record.
   - Fact: Checker lambdas | `check_walked_unknown_last` drops NK1245 when another error is already reported; probe each shape alone.
