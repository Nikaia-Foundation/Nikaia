1. **Cost:** three compile and `lower-std` cycles plus two long check rounds, about 45 minutes of waiting. One cycle was aborted because `nikaia fmt` had reindented old blocks in `check_core_args.nika`. One extra cycle came from finding the false refusals of lists and tuples written out only after the first build. My probe harness also needed three passes over its own slips (`first`, map syntax, names shadowing functions).
2. **Looked up:** how a function value's arguments are checked (`check_core_arguments_to_code`, then `check_core_argument_to_code_fits`, then `check_core_call_lent`), and how a named call types literals (`check_arguments.nika`, near line 970).
3. **Checks:** old-against-new probe matrix, `nikaia test --known`, 13 test filters at both settings, clippy, the fixpoint and pre-push. Wasted: the first filter round, because `tail` and `grep` hid failures and clippy's exit code, so I reran it; and the first pre-push, repeated after the one-word fix in `check_texts.nika`.
4. **One change:** builder.md should say that for a defect at a function value, the probe matrix includes each argument form (literal, list, tuple, array, byte, `if`) against its named-call twin before the first build.
5. **Issue lacked:**
   - `wrong I7`: `lent_to_a_mut_parameter` rightly answers `false`; its caller `check_core_call_lent` in `check_core_call.nika` ignored the answer.
   - `broke I7`: the other forms of the cause were not run (`s.run("ab")`, a view of a struct, `trim()`), and all of them failed too.
6. **Traps:**
   - Fact: Core | `nikaia fmt` on a pre-#2976 file such as `check_core_args.nika` reindents blocks you did not touch, so check `git diff` right after `fmt` and before starting the cycle.
   - Fact: Probes | A code parameter named like a declared function gives NK1343 "`await` is only allowed inside `async`" (`callee_named`, suspected), so give probe parameters names of their own.
   - Fact: Probes | A text field built only from literals and changed only in a lambda gives NK1171 for `push_str`, so change a number field in such a probe.
7. **Same area next:**
   - Fact: Function values | Arguments of a function value are typed in `check_core_arguments_to_code` (`check_core_args.nika`) and lent, kept or refused in `check_core_call_lent` (`check_core_call.nika`); a named call's twin is in `check_arguments.nika`.
   - Fact: Function values | `nikaia test --both-settings --filter function_value` ran 14 tests and `--filter function_field` 8, all green (2026-12-25, 82b2a2153b).
