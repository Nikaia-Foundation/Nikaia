1. **What cost the most:** finding the exemptions after I widened the check. Std's `and_modify` lambda (#684) failed in lower-std, and a grammar fold in tests/accepted was refused. Each one cost a full lower-std/build cycle plus test filters run under load, where flaky failures had to be rerun one by one.
2. **What I had to look up:**
   - That `Entry::and_modify`'s contract is `fn(ref V)` and its lambda changes its parameter without `mut` on purpose (#684).
   - That grammar fold steps change the accumulator in place (Part II 12.6).
   - Where lambda parameters are bound (`check_notes` `lambda_parameter`, `check_core_args_lambda`, `check_defaults_fold_part`).
3. **Checks:**
   - Ran: the old-binary fails-before runs, the new tests under `--both-settings`, the filters (entry, door, update, and_modify, seq_, map_, fold, lambda), a scan of tests/accepted, clippy, fmt, pre-push and the lower-std fixpoint.
   - Wasted:
     - a `nikaia check` loop over directories: it takes one FILE and only printed usage;
     - the map_/lambda filter runs under load: their failures were flakes.
4. **One change:** builder.md could say that a checker change which widens a refusal is first run on `lower-std` plus a `nikaia check` of every tests/accepted file, before any test filter.
5. **What the issue lacked:**
   - `knowledge: Lowering | std contracts hand lambdas `ref` parameters they change without `mut` (and_modify, #684), so a lambda mut-check must exempt lambdas handed to std methods.`
   - `knowledge: Core | grammar fold parts are lambdas whose accumulator is changed in place, so a check on lambda parameters must exempt them too.`
6. **Facts for the next builder:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr for a new refusal test; touch the file first, then --bless.`
   - `Fact: Core | nikaia check takes one FILE, not a directory; loop over files to check a tree.`
   - `Fact: Core | under parallel agent load, test filters such as map_ and lambda show flaky failures; rerun each failing test alone before blaming your change.`
7. `Fact: none`
