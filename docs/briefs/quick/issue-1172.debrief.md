1. The most turns went to a side defect: my new test filled a map with text literals and was refused (NK1106), and I read `check_core_stmt`, `check_texts` and `text_tiers` to find a suspected cause. The most waiting was the build cycles and pre-push (993 expectation tests).
2. I looked up where the report's host trait lives (`project_check.nika`, `ProjectCheckExplainHost`), which tests call `unrolling_report` (`it` `reflection.rs`, `project.rs`), and that `BTreeMap.extend` already had a test.
3. I ran the build, `lower-std` to its fixpoint, two `tests/compiler` programs, `it` `reflection::` and the `--comptime` project test, clippy and pre-push. Partly wasted: a second re-lower and build after I reverted an unrelated `fmt` hunk, and a first test run that failed on my own test program.
4. In `builder.md`: "after `nikaia fmt`, drop the hunks that are not yours before the first `lower-std`". That would have saved one cycle.
5. What the issue lacked:
   - `wrong I7`: none. The state note was right that `extend` works.
   - `rules-gap`: it did not name the existing test `a_map_extends_from_a_map_a_list_and_a_drain`, so *To build* items 1 and 2 read as open.
   - `rules-gap`: it did not name the callers of `unrolling_report` (`project.rs`, `testing.rs`, `reflection.rs`) that the move has to change.
6. Traps:
   - Fact: Tests and the gate | `nikaia test --project tests/compiler` can rewrite the `toolchain` line of the tracked `tests/compiler/nikaia.lock` to the local rustc; restore that file before ending, never commit it.
   - Fact: Lowering | A `.nika` function taking `f: fn(i64) -> T sync` is lowered to `&mut impl FnMut(i64) -> T`, so a Rust caller passes `&mut \|at\| ...`.
   - Fact: Tests and the gate | A `BTreeMap` or `HashMap` filled only with text literals and put into a struct field is refused with NK1106 (seen at ebf2a4ccd, 2026-12-23); returned directly, the `BTreeMap` form runs.
7. Fact: none
