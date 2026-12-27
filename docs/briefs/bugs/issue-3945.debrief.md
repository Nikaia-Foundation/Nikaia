1. **Most time:** two build and `lower-std` cycles (the second added two neighbour shapes and the `?.clone()` help), and about 60 hand-written probes to find how wide the gap was. A failed `--bless`, and running tests beside `--known` and the commit, cost a few more turns.
2. **Looked up:** which function refuses an element handed back, how a tail is checked apart from a `return` (`check_function_handed_back`), and how text lists reach the caller's keep. The brief could have named `check_core_leaves.nika` and `check_function.nika`.
3. **Checks:** the new test on old and new binary, the filters `handed_back`, `element` and `lambda`, 364 `it` tests, clippy, pre-push, and the `lower-std` fixpoint. Wasted: the first `an_element_a_list_keeps` filter (no file there yet), and the first `element` run, whose 2 failures did not recur in a quiet rerun; I did not find their cause.
4. **One change:** have builder.md say to list neighbour shapes from the checker function's own early `return`s before the first build; that would have saved the second cycle.
5. **Issue lacked:**
   - `wrong I7`: the suspected missing Index rule was only part; the rule existed but left out text, fields of elements, arms, call results and `mut` parameters.
   - `broke I7`: the cause's other forms were not probed (`ps[0].name`, a last value, an `if` arm, `make()[0]`).
   - `knowledge: Probes | A list from a call (let l = make()) may go into the caller's keep, so return l[0] is accepted there while let l = [s] is refused; probe both.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes no .stderr for a refused program that has none; create an empty one first.`
   - `Fact: Core | Do not run nikaia test --known or commit.nika beside a --both-settings run: on 2026-12-25 two tests failed once with "the settings disagree" and passed in a quiet rerun (cause not traced).`
   - `Fact: Lowering and lower-std | At a function's last value the body's own scope is already popped, only the parameters' frame stands, so a check there cannot look up a local by name.`
7. **Same area:**
   - `Fact: Values handed back | check_core_returns and check_core_a_kept_element_handed_back (check_core_leaves.nika) judge a return, check_function_handed_back (check_function.nika) a last value, a_lambda_result_of_its_own (check_lambdas.nika) a lambda.`
   - `Fact: Values handed back | return l[0].trim() of a local list is still NK1343 (2026-12-25, 11cd7c7b); buffers.nika's keep plan is suspected, not traced.`
