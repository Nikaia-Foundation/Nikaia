1. The cause took the most turns, because the failure did not reproduce. The tests passed alone and passed twice more with warm caches. I had to infer the race from the log (one test's exports showing another test's functions) and then trace where the output is copied. Reading `project_drive_c_library`, `project_drive_target_dir` and the shared `rlib` tree took about 10 calls. The Nikaia/Rust type mismatch (an f-string where an `fs::Path` was expected) cost one extra build cycle.

2. I looked up these things myself:
   - Where the project build's cargo target dir is chosen (the shared `rlib` cache when `CARGO_TARGET_DIR` is unset).
   - That `bin_name` for libraries is set in `project.rs`.
   - That the wrapper strips `NIKAIA_PROGRAM_TAG` from the crate name.
   - That the driver's gate removes `CARGO_TARGET_DIR`.
   The brief could have told me that same-named projects share one tree, and that a test failing only in a batch points at a shared-file race.

3. I ran the `wasm` filter on the old binary, twice, and it passed. That showed the failure is a race, so those runs were useful but gave no fails-before. I did not run a fails-before. After the fix I ran the filter twice more, then clippy, `pre-push` and the commit dry-run. I did not run a `project::tests` unit run or the other c-library tests, which I should have, since `bin_name` is shared code. Clippy output was cut off by `tail`, so I did not confirm it was green.

4. Add to the QA brief: "a test that fails in the driver's batch but passes alone is a shared-state race. Check names that collide in the shared `rlib` target tree (`~/.cache/nikaia/rlib`), starting with the artifact copy-out."

5. `rules-gap` (the QA input has no section for "red only in the batch"; it holds the log tails but no note on which tests ran concurrently).
   `knowledge: Core | Test programs that build a project of the same package name share Cargo's uplifted output file in the shared rlib tree, so parallel tests of one name can overwrite each other's artifact.`

6. Fact: Core | Two tests that call `nikaia build` on packages of one name (e.g. `vcfcheck`) in one batch share `rlib/<hash>/<triple>/debug/<name>.wasm`. Give each test a distinct package name, or make the crate name carry the project tag.
   Fact: Core | In `.nika`, `match` arms returning `f"..."` where an `fs::Path` is expected check fine but fail in rustc (E0308); build a `String` first and then `let p: fs::Path = s`.
   Fact: Core | `lower-std` rewrites `lowered/logic/*` and the `LOWERED_DIGEST` lines at HEAD. Commit them with the change, or `lowered-digest` goes red.

7. Fact: none
