1. **Most time:** the two build cycles (`lower-std`, build, `lower-std`, then the fixpoint build) and the expectations step of `pre-push.nika`. Turns were few. Finding the cause took about 8 turns, because the traced function was right but the fault sat one level up, in `a_walk_that_lends`.
2. **Looked up:** that `lent_walks` drives whether a lambda's parameter is lent, and that `open_walk_variable` only reads a receiver with one type argument. I also checked the known-defect convention: the `// Known defect` first line stays after `--known` moves the test.
3. **Checks run:** the probe and the 4-shape matrix on `$NIKAIA_OLD` and on the new binary; `--known`; four `--both-settings` filters (tuple, keys, lambda, values); clippy; the module unit test; `pre-push`, run twice; both red expectations on the old binary. Wasted: the module unit test (0 tests) and the second expectations run, which a saved log of the first would have spared. My stray `sleep` call was also useless.
4. **One change:** `pre-push.nika`'s expectations step should name its failing tests on a single line, and say whether each is red on `$NIKAIA_OLD` too. That would save a rerun and a separate check against the old binary.
5. **What the issue lacked:**
   - `wrong I7`: the traced cause (`tuple_let`/`a_tuple_part_is_lent`) is only where the symptom shows. The real cause is `a_walk_that_lends`: `open_walk_variable` returns null for `BTreeMap[K, V]`, so `keys()` never enters `lent_walks`.
   - `broke I5`: the probe was not a whole program. Its `BTreeMap[(i64, bool), String]()` constructor draws NK1245, and it gave no expected output.
   - `rules-gap`: the Found did not say that `values()` with a tuple pattern fails the same way; I found that shape myself.
6. Fact: Checker | A walk enters `lent_walks` only through `a_walk_that_lends` (`check_binds.nika`), and a lambda's tuple parameter copies its number parts only when that walk is lent, so a new `std` walk returning `Seq[ref X]` must pass that check.
   Fact: Probes | A map is written `let m: collections::BTreeMap[K, V] = collections::BTreeMap()`; `collections::BTreeMap[K, V]()` is NK1245.
   Fact: Core | On 2026-12-20 at 08289893e, `let_moved_read_again` and `a_moving_field_taken_out_of_a_parameter_still_keeps_it` are red in `pre-push`'s expectations on HEAD's binary too.
7. Fact: none
