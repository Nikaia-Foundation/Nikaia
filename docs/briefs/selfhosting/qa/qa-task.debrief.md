1. **Most turns.** I spent about 15 turns chasing the wrong cause. The stale `target/fast/nikaia` lowered the file wrongly, and `lower-std` still said "unchanged". I also ran `a_runs_iter_hands_its_numbers_to_all_and_any` on old binaries from `target/bins/` and read it as a checker regression. I only found the stale binary when I hand-patched the lowered line and built.
2. **Looked up.** I had to look up where `dereffed` and `copied_walks` are set, and that the `let __nikaia_item = *__nikaia_item;` line comes from `emit_core_calls.nika`. The brief could have said that a lowered file that does not compile after a merge usually means the merge's re-lowering used an older binary.
3. **Checks.**
   - Useful: the probe on the old binary, the hand-patch and build, `lower-std` run twice, the fixpoint check, and one test.
   - Wasted: reading `git diff 0bf90ece6 HEAD` of `check_core_method.nika`, and the bisecting of emit commits.
   - Not run: `pre-push.nika`, clippy and `cargo fmt`. No Rust changed, but the brief asks for pre-push, so that is a gap.
4. **Change.** Add a QA rule: when the build fails inside a `lowered/*.rs` file, patch that one line by hand and build. Then run `lower-std` with that binary and check whether the file regenerates. Do this before reading any source.
5. **Issue.** `complete`. A QA brief is not an issue. The `suite.log` named the file and line, which was enough.
6. **Fact: Lowering** | `lower-std` with a `target/fast/nikaia` older than HEAD prints "unchanged" even when its lowering of a file is stale or wrong. After a merge that re-lowers, rebuild the binary before trusting it. If the build is broken by a lowered file, hand-patch that line, build, and run `lower-std` again.
   **Fact: Core** | A test that fails on the binaries in `target/bins/` (built before the merge) says nothing about HEAD's compiler. Compare against a binary built from the current tree.
7. **Fact: none**
