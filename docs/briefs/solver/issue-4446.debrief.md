1. **Most time:** waiting on runs, not turns. I ran a full `lower-std` + build + `lower-std` cycle, which this pinned lane may not need, and then the whole package's `nikaia test` (126 tests) in the background. The file split itself took two turns.
2. **Looked up:** I had to find out myself that `packages/logic` is compiled into the compiler, with output in `crates/nikaia-compiler/src/lowered/logic/`. So a new file there adds a generated file and an index entry. The brief says "no lower-std while the change lies only in packages/logic", but that left open whether a *new file* counts. I also found that `sv_simplex.nika` names `sv_check_test_report` in a comment.
3. **Checks:** I ran the before-output of the three tests (useful), the lower-std cycle (wasted under the pin policy, though it did show the generated code accepts the split), the whole pinned package test (needed), and `pre-push` (needed). The lower-std cycle was the wasted one.
4. **Change:** the pinned-compiler section of the brief should say: "A new or removed `packages/logic/src` file also changes `lowered/logic/`. Leave that output uncommitted: the driver re-lowers it."
5. **Issue lacked:**
   - `knowledge: Core | packages/logic is lowered into the compiler (lowered/logic/lowered.rs), so adding a package file changes the compiler's lowered index.`
   - `rules-gap: the issue's "same output as before" did not say whether the test's file:line in the output may change; it must, since the tests moved.`
   - Otherwise complete: it gave the file, the line numbers and a clear Done-when.
6. Traps the next builder will meet:
   - `Fact: Packages | In the pinned solver lane, lowered/logic/*.rs is stale against committed packages/logic sources (sv_pb, sv_sat, ...), so any lower-std shows diffs you did not cause; do not commit them.`
   - `Fact: Packages | Package-file `use` lines are per file: a moved test block that calls `bigint::` needs its own `use std::bigint`.`
7. Fact for the next builder in this area:
   - `Fact: Solver | packages/logic/src/sv_check.nika is 966 lines of checker code and its tests are in sv_check_tests.nika (2026-12-20, 274a7045); pinned `nikaia test` of packages/logic gives 126 passed.`
