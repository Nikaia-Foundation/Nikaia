1. **Most cost:** waiting on the build cycle and the background test runs, not turns. Among turns, finding which commit fixed the probe took about six searches across commit subjects, `target/bins` and earlier reports. `git log -S prover_typed_lambda` settled it in one.
2. **Looked up:** how the prover finds a function by name (`called_name`, `named_as`, `prover_impl_mut_flags`), the `FnArg.ty` field, and the `prover_blocks_in` arms. A pointer to `prover_typed_lambda` and its commit would have saved most of this.
3. **Checks run:** the issue's probe and two variants on develop, the new test on the unfixed binary, one full cycle, a fixpoint rebuild compared by md5, the two lambda tests with `--both-settings`, `--filter lambda` and `--filter precondition`, clippy and pre-push.
   - **Wasted:** two `probe.nika` calls. One had `--file` before `--`; the other gave a scratchpad path, which the script refuses (it wants a path below the checkout). A method named `with` (a reserved word) also cost one run.
4. **One change:** the driver could check, before queueing, whether an issue's probe already passes at HEAD, and name the fixing commit (`git log -S` on a symbol the Found suspects). That would have flagged this duplicate before the run.
5. **What the issue lacked:**
   - broke I13: a duplicate of #3274, already fixed by 5f6ebba6b with a test of this exact probe before the issue was queued.
   - wrong I7: the issue suspected `scope.ints` in `prover_walk.nika`, and that was right for the `let` shape. But the issue missed the neighbour shape, a lambda passed to an fn-typed parameter, which still failed.
6. **Traps:**
   - Fact: Probes | `probe.nika -- --file F` needs F as a relative path below the checkout (for example `target/x/t.nika`), not in the scratchpad.
   - Fact: Probes | `with` is a reserved word, so a method or probe name `with` stops at the parser.
   - Fact: Core | When an issue's probe already passes, `git log -S <function the fix would add>` names the fixing commit faster than searching subjects.
7. **For the next builder (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | Lambda parameter types reach the prover through `ProverState.typed_lambdas`. It is filled by `prover_typed_lambda` from a `let`'s fn type, and by `prover_typed_lambda_args` from a callee's declared parameter (both 2026-12-07, 365e4762). It is read in `prover_blocks_in`'s `Closure` arm in `prover_walk.nika`.
   - Fact: Ledger and bounds proofs | A lambda passed to a std method (`map`, `filter`) or to a dependency's function is still not typed: `prover_declared_params` reads only the program's own items (2026-12-07, 365e4762).
