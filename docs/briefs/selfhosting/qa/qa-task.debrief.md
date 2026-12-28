Result: done
Tests: `cargo test --profile fast -p nikaia --test it range_spelling` passed 6 of 6; `nikaia test --both-settings --project tests/compiler --filter grammar_a_cut_range_passes_over` passed 1 of 1; the pre-push steps that ran were green.
Gate: green
Deviation: clippy was not run because no Rust changed.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Core | A `for` head in any `.nika` file that uses the inclusive `..` turns the Rust test `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning` red, so write `..<`, or end the line with `// the end included` where inclusive is meant (2026-12-28, da0541128b).
