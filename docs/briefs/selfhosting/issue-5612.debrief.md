My context was summarized mid-run, so (1) to (3) rest on that summary for the earlier part.

1. **Cost:** finding which stores through a held field must stay tied (the x and y probe matrices: `for_each`, `for`, alias, free function), then two rounds of slips in my own `views.nika` (6 type errors, then a rustc E0507).
2. **Looked up:** that the tie is decided in `handed_to` (`views.nika`), and how the ledger's `keeps` is asked there (`kept_by_callee`). I recall no ADR the brief should have handed me.
3. **Checks:** build, `lower-std`, fmt, clippy, pre-push, `unproved --check`, `warnings`, `test --known`, ten `--both-settings` filters.
   - Wasted: broad filters (`view` 569 tests, `lent` 278) overlapped, and the `ssh-keygen` failure was not mine. Clippy ran twice because I had filtered away its exit status the first time.
   - Not settled: why `lower_std_names_the_walker_it_was_built_from` failed once in a batch; it passed alone twice.
4. **One change:** builder.md's cycle should print exit codes and a hash of `lowered/` before and after the last `lower-std`; its grep-filtered output did not show me the fixpoint, so I ran build and `lower-std` again.
5. **Issue:**
   - `wrong I7`: it blamed `rsrc_function`, which already returns early for a result that holds no view; the cause was `handed_to`.
   - `rules-gap`: it did not name the neighbouring shapes that must stay tied (a store through a lambda parameter, a `for` name or an alias).
6. **Traps:**
   - Fact: Lowering | `match` on a tuple field of a local from `iter().nth(..) ?? return` lowers to a move out of a borrow (rustc E0507, NK1343); `.first()` or an index works (reported as a Found of #5612).
   - Fact: Core | `ssh-keygen` was missing on the builder machine on 2026-12-27, so `registry_check_asks_for_review` fails there whatever the change.
7. **Work area (views):**
   - Fact: Views and ties | In `views.nika`, `handed_to` decides whether a call on a subject's field ties an argument, `Here.made` with `PartOf` records which locals are part of such a field, and `a_variable_root` resolves them (baebdc12, 2026-12-27).
   - Fact: Views and ties | After a change there, run `nikaia test --both-settings --project tests/compiler --filter held_` (30 tests), then `ties` (8) and `trait_method` (23), all green in the #5612 run, 2026-12-27.
