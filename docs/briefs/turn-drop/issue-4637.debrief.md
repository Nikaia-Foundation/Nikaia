1. Most time: three uncached `lower-std` runs at about 5 min each, plus a 3.5 min `check` of one file. The first cycle was lost when rustc refused a signature `lower-std` had accepted. `pre-push` took 10 min.
2. Looked up: which types the checker keeps per name (`let_types`, only for a `let` without a written type), ADR-379's statement reordering, which identifiers Nikaia refuses, and which exits skip `unwalked_in_turn`.
3. Ran: three new tests (also on the old binary), filters turn/tree/box (both settings), sharing/lent/budget, clippy, fmt, pre-push, callgrind, page faults. Wasted: `nikaia check` on the compiler file (the next `lower-std` repeats it), one clippy rerun because I had cut its output, and two test calls with a `--skip` flag that `nikaia test` lacks.
4. In builder.md: remove `--skip nikaia_test::the_compiler_test_package` from the `nikaia test` advice, and say to lower a new helper's signature as a small probe before the first cycle; the latter would have saved one whole cycle.
5. Issue:
   - `rules-gap`: it did not say that an existing `.sharing` expectation (`a_tree_bound_in_a_turn_and_only_lent_is_not_walked_at_its_end`) changes with item 1.
   - `rules-gap`: it asked for a line per refused shape, but a tree beside `select` or `catch` never reaches `unwalked_in_turn`, so it can have none.
   - `knowledge: Lowering | ADR-379 may write an assignment before the ifs in front of it, so an emission that spans statements must compare the written order with the source order.`
6. Traps:
   - Fact: Core | `nikaia test` has no `--skip` flag; use a narrower `--filter`.
   - Fact: Core | After `pre-push.nika`, clippy and the tests, look at `git status`: `examples/http/nikaia.lock` had a rewritten `toolchain` line (I did not isolate which run wrote it).
   - Fact: Lowering | A function returning `Vec[ref T]` from two parameters, one itself a `Vec[ref T]`, passes the checker and fails in rustc with a missing lifetime (2026-12-22, d3299022).
7. Turn lane:
   - Fact: Turn regions | The life walk is `check_core_give_back_early` in `check_core_stmt.nika`, the fact `given_back_early` in `check_facts.nika`, the emission `emit_stmt_given_back` in `emit_stmt.nika`.
   - Fact: Turn regions | Marks must be reset inner first, since resetting an inner mark after an outer one moves the region forward again.
   - Fact: Turn regions | #4637's programs, `build --release --cpu=x86-64-v3`, faults from `wait4`: two trees a turn 4,283 to 2,232 page faults, one tree 123,906,384 to 123,906,343 Ir (2026-12-22, 0f30b8601 to d3299022).
