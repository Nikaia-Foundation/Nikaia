1. **Most time:** the build cycle (one `lower-std`, build, `lower-std`, then a second build for the fixpoint), about 15 minutes of waiting. The cause search itself took about 10 turns.
2. **Looked up:** where NK1171 "code has no method" is raised (`check_core_call_on_code`) and where a bare name is typed as a value (`function_as_a_value` in `check_decls.nika`). `where.nika` found both quickly, but the issue could have named them.
3. **Checks:** probes of the neighbours (`String`, a user function, a struct, `Array`) on `$NIKAIA_OLD` settled the cause in a few turns. Useful: the fixpoint build, the new test on both settings, the fails-before run, clippy, fmt and pre-push. One wasted run: `nikaia test --bless` on a test with no `.stderr` yet writes nothing. I had to pull the expected text out of the failure output with `sed`.
4. **One change:** builder.md should say how to record a new refusal test's `.stderr` when `--bless` creates nothing. That cost me two turns.
5. **The issue:**
   - `wrong I7`: the suspected "static-method resolution on the type path `Vec`" is not where the fault is. `Vec` named as a value got no type (Unknown) in `function_as_a_value`, so the method check was skipped.
   - `rules-gap`: the issue did not say that any made-up `Vec.x()` is accepted too, which is a quicker sign that the name itself has no type.
6. **Traps for the next builder:**
   - Fact: Probes | A bare `std` type name used as a value is typed only through `CheckState::function_as_a_value` (check_decls.nika), and a name it returns null for reads as Unknown, so every method called on it passes the checker silently.
   - Fact: Core | `nikaia test --filter NAME --bless` does not create a missing `.stderr`; copy the refusal from the failing run's output into `NAME.stderr` by hand.
   - Fact: Core | `nikaia fmt` puts the body of an `if` whose condition spans several lines one tab deeper, so take its output rather than hand-indenting.
7. Fact: none
