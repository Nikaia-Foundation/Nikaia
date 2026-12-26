1. **Most time:** nothing significant. The one red test named its directory, and `git ls-files` showed that nothing in it was tracked. Cost was about $0.14.
2. **Looked up:** the test's logic in `crates/nikaia/tests/it/examples.rs` and the move commit d44c055d51.
3. **Checks:** only `examples::no_example` after removing the directory; none wasted. I ran no clippy, fmt or pre-push because nothing changed in the tree. I did not check whether short-check steps after `cargo test --test it` had run; the driver's rerun covers that.
4. **One change:** have `qa-task.md` say that a red test with no matching commit may come from ignored leftovers in the checkout, so check `git status --ignored` on the path first.
5. **Issue:** complete (there was no issue; the input held the failing line).
6. Fact: Core | After a directory moves, its ignored `target/` stays behind, and `examples::no_example_is_neither_run_nor_declared` goes red on the otherwise empty `examples/NAME/` (seen 2026-12-26 with `examples/http` after d44c055d51); delete the leftover.
7. Fact: none
