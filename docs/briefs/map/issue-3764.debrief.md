1. **Most time:** waiting on builds: one `lower-std`/build/`lower-std` cycle, a second build to check the fixpoint, and the tests. Finding the cause took about 8 turns, going from the issue's hint to `prover_changes_here` and then `prover_mut_param_in`. One turn went to a broken `sed` (an empty line number).
2. **Looked up:**
   - The prover's call-effect functions: `prover_path_changed`, `prover_changes_here`, `prover_mut_params`.
   - That a code type marks a `mut` parameter with `Type.is_mut` in `generics` (`fn(mut S)`, #1134).
   - That `rebinds` also covers lambda parameters.
   - Where each body's walk starts (`raw_sink_mut_starts` in `prover_function`).
3. **Checks run:** the issue's probe and four neighbouring shapes on the old binary, the build cycle, a fixpoint rebuild, `cargo check --features compiler`, six filtered `nikaia test` runs, `--known`, and pre-push. Nothing was wasted. The fixpoint rebuild could be dropped when the second `lower-std` writes nothing new, but I had not recorded the hash after the first one.
4. **One change:** have builder.md say to save `git diff lowered | md5sum` between the two `lower-std` runs inside the cycle command. That decides the fixpoint without a third build.
5. **What the issue lacked or got wrong:**
   - `wrong I7`: the suspected path ("a field of `root` it changes is not followed") is never reached. The cause is `prover_mut_param_in`, which answers true for a callee that is not a free function.
   - `wrong I5`: the issue says the free generic wrapper `hash_with` fails the same way. On develop 78369d2b it already passed.
   - `knowledge: Lowering and lower-std | a code type's mut parameters are the is_mut flags of its generics (fn(mut S)), and a lambda for one must write fn(mut x) or it draws NK1102.`
6. Fact: Core | `prover_mut_param_in` answers "may change" for any callee that is not a free function of the program, so a new kind of callee (a code parameter, a local lambda) needs its own entry, as `code_params` now is for code parameters.
7. Fact: Ledger and bounds proofs | What a call may change is decided in `prover_changes_here` (`prover_walk.nika`), using `state.mut_params` for free functions and `state.code_params` for the body's code parameters (2026-12-13, commit a2595d5f).
