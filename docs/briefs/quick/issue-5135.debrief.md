1. Most time went to five build cycles of about 5 minutes and two pre-push runs, the first 13m38s. Avoidable cycles: a `String?` view refusal, the `unused_braces` warning, `emit_core_block` bypassed by mistake, and `self` being typed as a view. A needless `.clone()` forced the second pre-push.
2. I had to look up where captures are decided (`takes_of_a_lambda`, `a_task_takes_these`), that `scope.changed` and `mut_parameters` both drive the `*n` deref, and which `view_of` values mean a `for mut`.
3. I ran probes, `lower-std`, the build, the lambda/detached/mut_parameter tests at both settings, pre-push and clippy. Wasted: the first full pre-push (red on one warning) and the first `--bless`, which wrote nothing because no `.stderr` existed.
4. In `builder.md`: run `scripts/warnings.nika` on changed compiler `.nika` files before the first pre-push. It already asks this for new tests only.
5. What the issue lacked:
   - `broke I7`: the traced cause was not run in its other forms. `async(detached)`, a lambda's `mut` parameter, a `for mut` element and types that do not copy failed too. My report said `complete`, which was too kind.
   - `knowledge: Lowering and lower-std | A kept lambda's captures are decided in takes_of_a_lambda and a task's in a_task_takes_these (check_lambdas.nika), and written by emit_flow_kept and emit_flow_task.`
6. Traps:
   - `Fact: Lowering and lower-std | Rust cannot bind self again, so a capture fix that writes let NAME = ... before a closure must leave self out.`
   - `Fact: Lowering and lower-std | In a method that borrows self, the checker types self as a view, so ask takes_away of local.ty.owned().`
   - `Fact: Lowering and lower-std | Emit a lambda body through emit_core_block, which handles an async group; emit_stmt_block_opening_with alone skips it.`
   - `Fact: Probes | nikaia test --bless wrote no .stderr for a new refusal test until an empty NAME.stderr stood beside it.`
7. `Fact: none`
