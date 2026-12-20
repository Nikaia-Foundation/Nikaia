1. **What cost the most:** an empty `--filter` list. My `grep -l` ran from the wrong directory, so the list came out empty and `nikaia test` ran the whole `tests/compiler` suite for 10 minutes. It also left about 1.6 GB of cache. After that, three build cycles: one for an NK1301 slip (`.to_string()` on text), two for wording the help.
2. **What I looked up that the brief could have handed me:** that path calls go through `check_core_call_named_call` → `check_core_call_described` and method calls through `check_core_call_on`. Also that the checker has no source text, only `check_walked_written` (literals and names, `…` for the rest). Finding that a struct literal can't be written as the receiver cost about 5 turns.
3. **Checks:** the probe, `lower-std` ×2 per cycle, build, the new test (blessed, both settings, then fails-before on the old binary), the 4 NK1101 tests, clippy, pre-push. Wasted: the accidental full suite, and one cycle spent only on the help's wording.
4. **One change:** builder.md should say to check that a filter list built with `$(...)` is non-empty before running `nikaia test`, because an empty list runs everything.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, `check_arguments`, is the shared count check. The branch to change is in `check_core_call` (Expr::Call), before `check_core_call_described`.
   - `broke I5`: the expected help ``Write `P { x: 3 }.get()`.`` needs source text the checker doesn't have. The issue gave a figure that wasn't checked against a run.
   - The probe is missing `use std::fs` for its `fs::Root::path` line.
   - `knowledge: Core | Signature::takes_a_receiver() tells a method from an associated function in the checker.`
6. **Facts for the next builder:**
   - `Fact: Tests and the gate | A nikaia test filter list built from grep must be checked non-empty first, because zero --filter flags runs the whole suite.`
   - `Fact: Core | The checker has no source text: check_walked_written writes literals and names only and gives "…" for any other expression, so a help can't quote an arbitrary argument.`
   - `Fact: Core | A path call T::m(..) is checked in check_core_call_named_call (check_core_call.nika) and a method call x.m() in check_core_call_on.nika; both meet in check_crossings_arguments.`
