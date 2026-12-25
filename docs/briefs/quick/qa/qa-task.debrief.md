**(1) Cost:** little overall, about eight tool turns. The biggest single output was listing `docs/briefs/quick/` next to reading `qa-input.txt`; one `cargo test` build for `range_spelling` was the only real wait.

**(2) Looked up:** the range-spelling rule in `range_spelling.rs`, the test's `.stdout` to confirm `1..3` meant three values, and whether the binary predated HEAD. The brief could have quoted the failing file and line; `qa-input.txt` already did.

**(3) Checks:** the new test in both settings, `range_spelling::` (6/6), `nikaia fmt`, `cargo fmt --all` and `pre-push.nika`. `cargo fmt --all` was wasted, since no Rust changed. I rightly skipped clippy.

**(4) Change:** run `range_spelling::` in the driver's or builder's short checks whenever a commit adds or changes a `.nika` file, so this never reaches QA.

**(5) Issue:** complete.

**(6)**
Fact: Core | A new `.nika` file with a `for` over `a..b` fails `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning`; write `a..<b+1`, or end the line with `// the end included`, and run `cargo test --profile fast -p nikaia --test it -- range_spelling::`.

**(7)** Fact: none
