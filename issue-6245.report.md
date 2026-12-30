Result: done
Tests: `nikaia test --known --filter a_comment_in_a_test_names_a_rust_test_that_exists` failed before the fix (79 paths that lead nowhere) and passed after it, which moved the test into `tests/compiler/tests/`; the moved test passes with `--both-settings` and again at HEAD after the commit; `nikaia test --project tests/language` 445 passed, 0 failed; `cargo clippy --all-targets -- -D warnings` ended without an error
Gate: green
Deviation: none
Found: 19 files outside the tests, the changelog, `docs/history` and the decision records name `crates/nikaia/tests/X.rs` without `it/`; `git grep -lE 'crates/nikaia/tests/[a-z0-9_]+[.]rs' -- . ':!CHANGELOG.md' ':!docs/history' ':!docs/specification/adr' ':!tests'` lists them, e.g. `benches/awaits.nika`, `crates/nikaia-compiler/src/rust.nika`, `crates/nikaia-std/std.contracts`, `docs/mutex-floor.md`
Found: `benches/overlap/README.md` line 7 names `crates/nikaia/tests/ordering.rs`, which exists neither there nor under `it/`
Found: 117 mentions in 92 files of `docs/specification/adr/` name `crates/nikaia/tests/X.rs` where the file is at `crates/nikaia/tests/it/X.rs`
Found: about ten comments in `crates/nikaia/tests/it/*.rs` use the short form without `it/`, e.g. `entry_points.rs` line 5: "(`project::check`, `tests/c_library.rs`)"; the new test does not look for this form
Needs: none
Changelog: none
Issue: broke I5, the Found names no file and no command that shows the defect, only "several tests"
Owner: none
Comment: none
Friction: none worth naming; the one extra round was pre-push's `derived` step turning red after a change to comments only
Pushed: local 7aa3607a84912378ad1040a318121791e1f7e474
Commit: The tests name the Rust tests where they are, in `crates/nikaia/tests/it/` (Fixes #6245)
Files: tests/compiler/tests/known/a_comment_in_a_test_names_a_rust_test_that_exists.nika tests/compiler/tests/known/a_comment_in_a_test_names_a_rust_test_that_exists.stdout crates/nikaia/tests/it/keeps.rs crates/nikaia/tests/it/process_exit.rs tests/compiler/tests/a_comment_in_a_test_names_a_rust_test_that_exists.nika tests/compiler/tests/a_comment_in_a_test_names_a_rust_test_that_exists.stdout tests/language/nikaia.derived tests/language/nikaia.lock tests/language/src/build_time/build_time.nika tests/language/src/build_time/comptime.nika tests/language/src/build_time/comptime_item.nika tests/language/src/build_time/fixed_map.nika tests/language/src/build_time/grammar_at_build_time.nika tests/language/src/build_time/option_defaults.nika tests/language/src/compiler/defects_found_running.nika tests/language/src/compiler/lowering_costs.nika tests/language/src/compiler/reader_shapes.nika tests/language/src/compiler/self_hosting.nika tests/language/src/errors/catch_handler.nika tests/language/src/errors/lowering.nika tests/language/src/errors/sums.nika tests/language/src/errors/types.nika tests/language/src/files/paths.nika tests/language/src/flow/else_if.nika tests/language/src/flow/jump_guards.nika tests/language/src/flow/jumps.nika tests/language/src/flow/returns.nika tests/language/src/functions/foreign_declarations.nika tests/language/src/functions/pausing_lambdas.nika tests/language/src/functions/sync_of_a_lambda.nika tests/language/src/functions/types.nika tests/language/src/lists/anonymous_constructors.nika tests/language/src/lists/fixed_size_array.nika tests/language/src/lists/indexing.nika tests/language/src/lists/map_reads.nika tests/language/src/lists/operators.nika tests/language/src/lists/sequence_shapes.nika tests/language/src/names/four_words_freed.nika tests/language/src/names/from_is_a_name.nika tests/language/src/names/reserved_below.nika tests/language/src/nullable/coalescing.nika tests/language/src/nullable/mixed_arms.nika tests/language/src/nullable/nullable.nika tests/language/src/numbers/bits.nika tests/language/src/numbers/by_use.nika tests/language/src/numbers/integer_widening.nika tests/language/src/numbers/methods.nika tests/language/src/numbers/overflow.nika tests/language/src/patterns/list_patterns.nika tests/language/src/patterns/match_views.nika tests/language/src/patterns/tuple_let.nika tests/language/src/shared/shared.nika tests/language/src/shared/update_doors.nika tests/language/src/shared/witness_door.nika tests/language/src/shared/word_locks.nika tests/language/src/tasks/channels.nika tests/language/src/tasks/duration.nika tests/language/src/tasks/joining.nika tests/language/src/tasks/parallel_walks.nika tests/language/src/tasks/racing.nika tests/language/src/tasks/tasks.nika tests/language/src/text/concatenation.nika tests/language/src/text/holes.nika tests/language/src/text/literals.nika tests/language/src/text/tiers.nika tests/language/src/types/comparison.nika tests/language/src/types/dsl_parameters.nika tests/language/src/types/field_defaults.nika tests/language/src/types/own_methods.nika tests/language/src/types/recursive_types.nika tests/language/src/types/reflection.nika tests/language/src/types/shape_bounds.nika tests/language/src/types/std_bounds.nika tests/language/src/types/traits.nika tests/language/src/types/with_copy.nika tests/language/src/views/borrowed_subject.nika tests/language/src/views/handed_back.nika tests/language/src/views/handed_over.nika tests/language/src/views/kept.nika tests/language/src/views/lending.nika tests/language/src/views/lent_arguments.nika tests/language/src/views/mut_bindings.nika tests/language/src/views/slices.nika tests/language/src/views/stored_views.nika tests/language/src/views/tether_keep.nika
Fixes: #6245

> The issue (#6245) is finished. Every comment in the tests that names a Rust test by its path under `crates/nikaia/tests/` now points to a file that exists.
> 
> **What was wrong:** 79 test files each had one path of the form `crates/nikaia/tests/X.rs` that led nowhere, 77 of them in `tests/language/src` and two in `crates/nikaia/tests/it` (`keeps.rs`, `process_exit.rs`). For every one, the file of that name exists under `it/`, so only the path changed.
> 
> **Commits (local, not pushed):**
> - `6564dea743` adds the known defect. It looks up every such path in `tests/` and `crates/nikaia/tests/` and prints those that lead nowhere; before the fix it listed 79.
> - `7aa3607a84` (`Fixes #6245`) corrects the paths. `nikaia test --known` moved the test to `tests/compiler/tests/a_comment_in_a_test_names_a_rust_test_that_exists.nika`, so a new stale path of this form turns it red. The commit also holds the regenerated `nikaia.derived` and `nikaia.lock` of `tests/language`, which record hashes of the edited sources.
> 
> **Checks:** the new test passes with `--both-settings`, all 445 tests of `tests/language` pass, and clippy and pre-push are green.
> 
> **Also stale, not changed, since the issue names only tests:**
> - **Same path without `it/`, outside the tests:** 19 files.
>   - five files in `benches/`, plus `benches/overlap/README.md`, which names an `ordering.rs` that is gone altogether
>   - `rust.nika` and `sysroot_cache.nika` in `crates/nikaia-compiler/src`
>   - `lib.rs` and `std.contracts` of `nikaia-std`
>   - `examples/errors.rs`, `src/describe.rs` and `src/parser/mod.rs` of `crates/nikaia`
>   - `crates/orchestrator/src/project.rs`
>   - `error-corpus.md`, `handoff.md`, `mutex-floor.md`, `solver-workload.md` and `stored-views.md` in `docs/`
> - **Decision records:** 117 mentions in 92 files under `docs/specification/adr/`. `docs/history` and the changelog have some too, but those describe the past.
> - **A shorter form:** about ten comments in `crates/nikaia/tests/it/*.rs` say `tests/X.rs`, for example `tests/c_library.rs` in `entry_points.rs`. The new test does not look for this form.
> 
> The compiler's `.nika` files and `std.contracts` need a `lower-std` and build cycle even for a comment, so they would fit best in the next change there.
