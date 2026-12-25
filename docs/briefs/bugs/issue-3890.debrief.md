1. **Most time:** four build and `lower-std` cycles, one over 10 minutes on a loaded machine. Two of them only corrected false refusals: names bound from a lent `match`, `let` or tuple, then `first`/`last`/`max_by_key`. One was lost to an NK1205 slip in my own code.
2. **Looked up:** how the checker marks a name as lent (`lent`, `lent_lets`, `lent_part_refs`, `got_refs`, `arm_bound`), what `method_callees` is keyed by, and that #2990 and #3462 wrote the neighbouring checks.
3. **Checks:** about 80 probe shapes on the old and new binary, all of `tests/compiler` with both settings (4451 passed), clippy, the fixpoint and pre-push. Partly wasted: the `--filter kept` run before the full one, and one probe round on a binary whose `lower-std` had failed. I did not run the `text_tiers::` `it` tests, which Core names for lending changes, and the report does not say so.
4. **One change:** `builder.md` should say that a new refusal needs its accepted neighbours probed before the first build (parameter, alias, `for`, `match`, tuple `let`, `std` finder). I had many, but `first`/`last` through a `match` came too late.
5. **Issue lacked:**
   - `rules-gap`: no list of accepted shapes the new refusal must leave alone.
   - `rules-gap`: only a local pushed into a `Vec` was named; calls, literals, variants, tuple parts, `match` bindings and map `insert` failed too.
   - `wrong I6`: it expects a help naming `.clone()` "as the text twin", but the text twin's help does not name it, and a clone alone is refused too.
   - The suspected cause was right.
6. **Traps:**
   - Fact: Checker and views | A name bound by `let`, `match` or a tuple pattern from a lent parameter has an owned type and `lent == false`, so a refusal of "owned" values must ask `flow.own_names`, not the type.
   - Fact: Checker and views | `std` finders (`Vec::first`, `last`, `Seq::max_by_key`) are typed `T?` without a view mark but hand back `Option<&T>`, and `flow.std_gets` holds only `get`.
   - Fact: Lowering and lower-std | A cycle script must stop when the first `lower-std` refuses, or the probes after it run on the previous binary and look like results.
7. **Same area:**
   - Fact: Checker and views | Refusals of values kept where views are declared are in `check_core_call_on_own_kept_as_a_view` and `check_core_call_on_part_outlived` (`check_core_call_on.nika`); tests are `own_value_kept_*`, `own_part_kept_*` and `views_of_lent_values_are_kept`.
   - Fact: Checker and views | `nikaia test --both-settings --project tests/compiler --filter kept` ran 188 programs in 56 s (2026-12-25, tree before 46b06dc83d).
