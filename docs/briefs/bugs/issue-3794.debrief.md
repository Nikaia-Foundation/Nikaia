1. Most time went on waiting: one build cycle with two `lower-std` runs, then two background check runs, plus a 3-minute `check` of `packages/logic`. The first `lower-std` (2m46s) was lost to a `??` over two map reads that the checker refuses.
2. I looked up how the AST holds a qualified callee (`Expr::Path`), the helpers `called_name` and `unaliased_in`, the three places that build `VcAsk`, and whether the ledger file writes `stores`.
3. I ran shape probes on the old and new binaries, the fixpoint, clippy, pre-push (1029 expectations), eight test filters, and `check` over 35 entry files and all scripts. Wasted: a filter round with `--skip`, which `nikaia test` refuses, and a project loop that ran `nikaia check` without a file. My first package loop passed several files at once and hid its errors, so it proved nothing either.
4. Correct `builder.md`: it recommends `--skip nikaia_test::the_compiler_test_package`, but `nikaia test` has no `--skip`. A ready command for "check every example, package and script for false refusals" would have saved the most.
5. What the issue lacked:
   - `wrong I7`: the suspected `vc_owns` call was not at fault. `vc_variable` reads only `Expr::Variable`, so `call.callee` was null for every path.
   - `wrong I5`: the probe as written stops at NK1383, because `all[0].len()` must be `all[0].bytes.len()`.
   - `broke I7`: the cause was not run in its other forms (own type's function, alias, `mut` parameter, returned view), and all of them failed.
   - `knowledge: Lowering and lower-std | A pass that names a callee uses called_name plus unaliased_in, since vc_variable-style matches miss Expr::Path and f[T](..).`
6. Traps:
   - `Fact: Probes | nikaia check needs a FILE argument; run in a project directory without one it prints a usage error, so a loop that greps only for NK codes looks green.`
   - `Fact: Every run | nikaia test has no --skip option; only --filter narrows a run.`
   - `Fact: Lowering and lower-std | FnContract.stores is not written to nikaia.contracts, so a caller in another package never sees which parameter a function stores a view into.`
7. View checks (new topic):
   - `Fact: View changes (NK2305) | The walk is crates/nikaia-compiler/src/view_changes.nika; VcAsk is built in emit_contracts.nika, crates/nikaia/src/ledger_columns.nika and crates/nikaia/src/view_changes.rs, so a new field goes into all three.`
   - `Fact: View changes (NK2305) | nikaia check packages/logic/src/main.nika took 3m01s (2026-12-23, the build committed as 7d3be254), so give it more than a 100 s timeout.`
