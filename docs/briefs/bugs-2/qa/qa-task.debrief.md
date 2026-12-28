Result: done
Tests: new test `kept_code_that_ends_in_return_hands_it_back` panics on the old binary and passes now; `--filter kept_code` 3 passed; `--filter fmt` 20 passed; `cargo test --test it a_run_and_a_kept_lambda` 1 passed; `unproved.nika --check` overflow 885, current with the ledger; pre-push green including 1451 expectations; clippy passed; the whole `--test it` set was not rerun
Gate: green
Deviation: `lowered.rs` went into both commits, as `commit.nika` requires it with any lowered file; `nikaia fmt`'s re-indentation of untouched lines was left out (#4100)
Found: none
Needs: none
Changelog: A stored or kept lambda that pauses and ends in `return` hands its value back instead of panicking with `entered unreachable code`.
Issue: complete
Owner: none
Comment: #5909, its commit (58050ee254) made such lambdas panic at run time, fixed in 2f096246e4 before either was pushed.
Friction: the compiler build and the `unproved` site listing, several minutes each
Fact: Core | `nikaia fmt` on `emit_core_flow.nika` and `fmt.nika` re-indents lines you did not touch (2026-12-28, 2f096246e4, #4100), so check `git diff --stat` after formatting and keep only your own hunks.
