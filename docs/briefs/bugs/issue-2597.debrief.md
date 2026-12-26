1. **Most turns:** a false refusal I caused myself. My first fix set `local.lent`, which also refused `let want = wanted.1` in `project_tests.nika:1316`. That cost a full `lower-std` cycle. I then moved the bindings to a separate set (`walk_lent_tuples`), which also needed a lent-let branch in `check_core_stmt_let`. Context then ran out once, and missing `--bless` output cost a few more turns.
2. **Had to look up:**
   - How a `for` decides `lent`: `check_core_stmt_for`, `lent_walks`, `a_walk_that_lends`.
   - That a struct element is safe through `view_of_type` while a tuple has no view.
   - Where `hands_over_path_of` sits.
   - That `check_core_stmt_a_tuple` already existed. I defined it a second time and got NK1148.
3. **Checks:**
   - Ran: the probe matrix on old and new binaries, two `lower-std` cycles plus the fixpoint check, and the new test with `--both-settings`.
   - Also ran the `tests/compiler` filters let_lent, borrowed, tuple, iter_ and walk, then `cargo fmt` and `pre-push`.
   - Wasted: the first cycle with `local.lent`, and the `--bless` run that wrote nothing.
4. **One change:** builder.md should tell a checker fix to grep `crates/nikaia-std/src/compiler/*.nika` for the pattern it changes (here a `let` over a part of a borrowed tuple) before the first build. Self-hosted compiler code is the biggest consumer of checker rules.
5. **What the issue lacked:**
   - `knowledge: Lowering | a .iter() for-binding is not lent (no local.lent); struct elements are covered only by view_of_type, tuples by nothing.`
   - `rules-gap`: the issue named no compiler sites that bind a part of an `.iter()`-walked tuple (the `project_tests.nika:1316` let), which a new refusal must keep accepting.
6. **Traps:**
   - Fact: Core | `nikaia test --filter X --bless` writes no `.stderr` for a new refusal test; write it from the `nikaia check FILE` output, run in `tests/compiler`.
   - Fact: Lowering | setting `local.lent` on a for-binding also turns `let x = p.N` into a lent let, so a new borrow rule belongs in its own `CheckFlow` set read only by the hand-over check.
   - Fact: Core | before adding a helper to `check_core_stmt.nika`, grep for it: names like `check_core_stmt_a_tuple` already exist, and a second definition is NK1148.
7. **Work area:** `Fact: none`. The brief named no topic section, and I measured nothing.
