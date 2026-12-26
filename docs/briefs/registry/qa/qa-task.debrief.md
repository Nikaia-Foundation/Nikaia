**(1) Cost:** Nothing significant. The red step was one test and its failing line was in `qa-input.txt`; the run took about ten tool calls.

**(2) Looked up:** Only the test's rule in `range_spelling.rs`, which scans `.nika` for a bare `..` in a `for` head. No ADR was needed.

**(3) Checks:** I ran `nikaia test --filter a_choice_viewing_a_temporary`, `cargo test ... range_spelling::`, `pre-push.nika` and the commit dry run. None was wasted; the `fmt --help` call was.

**(4) One change:** Have the builder's cheap checks run `range_spelling::` when a `.nika` file is added or changed. The added test would then have been caught before the push queue.

**(5) Issue:** complete

**(6)**
Fact: Core | A `for` head written `a..b` in any `.nika` of the tree, refused test programs included, turns `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning` red: write `..<`, or end the line with `// the end included` (684e835b, 2026-12-26).

**(7)**
Fact: none
