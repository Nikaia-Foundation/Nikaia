**(1) Cost:** almost nothing went to waste; the most time went into the build and test calls after the cause was clear from the input's failing lines.

**(2) Looked up:** only the `range_spelling` test source and the failing program; the input named both.

**(3) Checks:** `range_spelling::` (6 passed), the changed program with `--both-settings`, pre-push and the commit dry run were all useful. None was clearly wasted: the build was needed because the binary predated HEAD's `d2ca5c9426`.

**(4) One change:** builders who add a `.nika` test should run `cargo test --profile fast -p nikaia --test it -- range_spelling::` before committing. That would have prevented this QA run.

**(5) Issue gaps:** complete

**(6)**
Fact: Core | A `.nika` with a `for` head using a bare `..` turns `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning` red, so write `0..<n`, or end the line with `// the end included` when the inclusive end is meant.

**(7)**
Fact: none
