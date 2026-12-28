Result: done
Tests: `a_match_hands_a_lent_argument_what_its_arm_bound` with `--both-settings` passed (1 of 1); `cargo test --profile fast -p nikaia --test it range_spelling` passed (6 of 6); the full suite was not rerun.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Pushed: local 760a471059064a98ade39c0c2f790c3752b73436
Commit: A test loop that includes its end is written 0..<4, so the old-spelling scan passes (Part of #5938)
Files: tests/compiler/tests/a_match_hands_a_lent_argument_what_its_arm_bound.nika

> The short checks had one red test, `range_spelling`, and it's fixed in a local commit (760a4710), not pushed.
> 
> **Cause:** the test program added by the `match` fix (#5938, commit 509f9cbe60) wrote its loop as `for n in 0..3`, meaning 3 to be included. The scan can't tell that from a range left on the old spelling. I rewrote it as `for n in 0..<4`, which runs the same four turns, so the expected output is unchanged.
> 
> **Checked:** after building the compiler at HEAD, that program passes on both settings and all six `range_spelling` tests pass. The pre-push check was green on the staged file. No Rust changed, so I didn't run clippy, and I didn't rerun the full test list.
