1. **Cost:** most went on the second commit. My `stored_method_arguments` had no effect for a whole build cycle because `lends_in` never answers for a method's parameter. Before that, `nikaia fmt` churned `views.nika`, and my first version of the main fix regressed `bytes_a_kept_cut_of_a_parameter_keeps_the_file_mapped`.
2. **Looked up:** how a function's `stores` column reaches the buffer plan, and which key (`method#k`) the emitter asks for. Also `lends_in` against `lends_in_own`, and ADR-373 D4 (a kept cut of `Bytes` stays a count on its owner).
3. **Checks:** `lower-std` cycles with fixpoint, `tests/compiler` filters at both settings, `it` modules, clippy, pre-push, and the new tests on the old binary. Wasted: `units::keeps/views/buffers` filters (match no test), a pre-push with nothing staged (skips most checks), and one full round repeated because I probed two types with the same method name only after it. I also lost the output of the one failing `keep` batch by filtering it.
4. **One change:** have builder.md say to probe the free-function, method and same-name-on-two-types forms before the first build.
5. **Issue lacked:**
   - `knowledge: Lowering | An owned Bytes slot stores a counted cut, not a view, so a Bytes parameter kept there must not be lent (ADR-373 D4).`
   - Otherwise `complete`. The method form and the struct-literal form were separate defects I found beside it.
6. **Traps:**
   - `Fact: Lowering | For a method's contract ask lends_in_own, not lends_in, which returns false for most of a method's plain parameters.`
   - `Fact: Core | nikaia fmt on views.nika or buffers.nika rewrites unrelated blocks; format a scratch copy and take over only your own hunks.`
   - `Fact: Core | pre-push.nika checks only staged files, so stage yours first or most checks say skipped.`
   - `Fact: Core | Write a test batch's full output to a file and filter afterwards, or a failure that happens once cannot be explained.`
7. **Work area (views and keeps):**
   - `Fact: Views and keeps | Key files: keeps.nika (what is lent), views.nika places_of (the stores column), buffers.nika stored_arguments and stored_method_arguments (the caller's keep), emit_keeps.nika argument_keep.`
   - `Fact: Views and keeps | Check with nikaia test --both-settings --project tests/compiler --filter kept (184 passed) and --filter view (469 passed), 2026-12-25, tree of 8092f064.`
