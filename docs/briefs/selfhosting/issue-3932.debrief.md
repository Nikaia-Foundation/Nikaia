Result: done
Tests: `nikaia test --std` 370 passed, 0 failed (22 new for `error`, expected texts taken from the Rust source's own output); the three new compiler tests pass with `--both-settings` on the final build and fail on the unfixed compiler; on an earlier build of the change the filters `cut` (84), `bytes` (105) and `view_field` (21) passed, and `lent` had 1 failure in 321, then passed on the rerun; tested on the final state, not on each of the four commits; no full suite
Gate: green
Deviation: `render*` take the source as `Bytes`, and `fail`, `external` and `refusal` take the message as `String`, a choice the issue leaves open
Deviation: `Lines.excerpt` has a guard that never triggers, because the prover does not see that the results of its two searches lie within the line's bounds, and the unproved ledger may not grow
Deviation: `clippy::collapsible_match` joined the allow list of `parser_runtime` in `crates/nikaia-std/src/lib.rs`, because the lowered `error.rs` triggers it; it is the only hand-written Rust changed
Deviation: three fixes outside `error.nika` went in as their own commits because the move needed them: `-> Self` in a static call, ten `u8` methods, `cut` on a field that views a `Bytes`
Found: `a_struct_built_in_a_steps_lambda_over_a_lent_list_views_it` failed once with "the settings disagree" in a batch run of the filter `lent`, then passed every rerun; cause not found
Found: `trait Made { fn maybe(n: i64) -> Self? sync }` gives NK1343 (rustc: `Self` is not `Sized`), and so does `-> Vec[Self]`
Found: `Shelf::holding(8).item + 1` on a generic type is refused with NK1245, while `let n: i64 = 8` and then `Shelf::holding(n).item + 1` builds
Found: the prover does not use the bounds of `.clamp`, nor that a `find` or `position` result lies within the length, so indexing after them gives NK1313
Found: `scripts/warnings.nika -- packages/parser-generator/runtime crates/nikaia-compiler/src` prints `warnings green: 0 in 0 files counted, none above the census`: a directory counts no files and is still green
Needs: none
Changelog: A static call of a function that returns `-> Self` now builds, `u8` has `max`, `min`, `clamp`, `pow` and six more methods of the other integers, and `cut` works on a struct's field that views a `Bytes`.
Issue: complete
Owner: none
Comment: #5897, `Diagnostics::record`, `record_if_begun` and `keep` are not in `packages/parser-generator/runtime/error.nika` and are still to be added there
Friction: the proof check came only after the first complete `error.nika`, so its offset arithmetic was rewritten and the build, tests and gates were run again
Fact: Core | `scripts/warnings.nika` counts only files named one by one; given a directory it reports green over 0 files (2026-12-28, 8557597222).
Fact: Core | `target/fast/nikaia check FILE --unproved-checks=error` lists a runtime package's unproved sites as NK1313 without a build, so run it before the first `lower-std` (2026-12-28, 8557597222).
Fact: lowering | The prover understands `.min(x)`, `.max(0)`, an `if` guard with an early return, and `checked_*`/`saturating_*`, but not `.clamp`, `if`/`match` values or the results of `find`/`position` (2026-12-28, 8557597222).
