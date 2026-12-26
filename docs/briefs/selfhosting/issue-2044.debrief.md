1. **What cost the most:** the first lower-std and build cycle, which failed with E0432. My edited `process.rs` imported `crate::runtime::invalid_entries` before lower-std had written it, and the failure also stopped the runtime from being lowered. A second build then failed with E0308: in the runtime, `String` lowers to `block::Text`, so the call had to move ahead of the `Vec<String>` conversion.
2. **What I looked up:**
   - That `String::quoted()` matches Rust's `{:?}` (spec 10-nikaia-light.md, around line 1215).
   - That the Rust tests had already moved to `process_a_childs_environment_is_cleared_removed_then_set` (#2082).
   - That nikaia-std's runtime has its own clippy allow list in `lib.rs`, before `pub mod runtime`.
3. **Checks:**
   - Ran: a scratch `nikaia run` of the moved functions (exact text match), the two process tests with `--both-settings`, clippy, `process::` unit tests, pre-push, and the lower-std fixpoint.
   - Wasted: the first background cycle, and the `process::` unit test run, which ran 0 tests.
4. **Change that would save the most:** have builder.md say that a `crates/nikaia-std/src/*.rs` call to a new `runtime/*.nika` fn needs HEAD's `.rs` kept for the first `lower-std`. The facts line on this covers only `io.rs` and probes.
5. **What the issue lacked:**
   - `wrong I3`: the Rust tests at process.rs 855-870 no longer exist; #2082 moved them into the program test named above.
   - `rules-gap`: no mention that a runtime fn lowers to `Text`-typed slices, so the Rust caller must pass the `block::List`s, not its own `Vec<String>`s.
   - `knowledge: Lowering and lower-std | String::quoted() gives Rust's {:?} text, so a {name:?} message moves to Nikaia unchanged.`
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | A `nikaia-std/src/*.rs` that imports a runtime fn added in the same change fails the first cycle (E0432) and stops the runtime from lowering; run the first `lower-std` with HEAD's `.rs`, then put the edit back and build.
   - Fact: Lowering and lower-std | A runtime `.nika` fn taking `ref Vec[String]` lowers to `&[block::Text]`, so a Rust caller passes its `block::List` before converting it to `Vec<String>`.
   - Fact: Lowering and lower-std | A `null` test followed by a read of the local lowers to `.as_ref().unwrap()`, which clippy's `unnecessary_unwrap` refuses in nikaia-std; it is allowed on `pub mod runtime` in `crates/nikaia-std/src/lib.rs` (since 1129c847b).
7. **Next builder in this area:** Fact: none
