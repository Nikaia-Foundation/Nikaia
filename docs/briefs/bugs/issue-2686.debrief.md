1. **Most turns or time:** the build cycles. Three `lower-std`/build/fixpoint rounds took about 10 minutes each, and one was killed by the interruption and had to be run again. The NK1341 test took three bless rounds: `--bless` does not create a `.stderr` file, and `eprintln` writes line breaks as a literal `\n`. Then the `.stderr` version failed only under `--both-settings`, so I switched it to `.stdout`.
2. **Looked up that the brief could have handed me:**
   - Where a test program is checked: `packages_of_file` → `project_tests_program_manifest` in `project.rs`.
   - Where it is collected: `modules_collect_program_test` gives it no foreign crates, and Rust `program_test_open` uses `no_foreign()`.
   - Where NK1341 is raised: `a_use_refused`, called through `ModulesHost::use_refused`.
   - The ADR-269 D22 text added in commit 7f4717232.
3. **Checks run:**
   - Worth it: the issue probe on the old and new binaries; both new tests with `--both-settings` and against `$NIKAIA_OLD`; 14 related programs (NK1339/1340/1341, `lsp_diagnostics*`, the test-program and package tests); clippy; `--lib project::` and `modules::`; pre-push.
   - Wasted: two `.stderr` bless rounds, and `--lib modules::`, which ran 0 tests.
4. **One change that would save the most:** builder.md should say that `--bless` only rewrites a `.stderr` that already exists, and that a child's refusal belongs in `.stdout`, printed line by line with `println`.
5. **What the issue lacked:**
   - `broke I7`: no file or function named for the cause. It was `project_tests_program_manifest` and the program `nikaia.toml` that `project_tests.nika` writes, and they named only the tested package.
   - `rules-gap`: the issue did not say whether a Rust crate the package declares is in scope. D22's "as the package's own code may" suggests it is, so it went to a `Found:` line.
   - `knowledge: Lowering | modules_foreign_beside(at, host) gives a file's project Rust crates without any change to the host.`
6. **Traps the next builder will meet:**
   - `Fact: Core | eprintln/println of text holding line breaks writes them as literal \n; print a child's output line by line.`
   - `Fact: Core | nikaia test --bless never creates a .stderr; touch an empty one first.`
   - `Fact: Core | a .stderr test that relays a child's refusal can pass with --filter and fail under --both-settings; use .stdout.`
7. **For the next builder in this area:**
   - `Fact: Test programs | project_tests_program_manifest and project_tests_program_toml (project_tests.nika) decide what tests/NAME.nika reaches; Rust crates are left out as of commit 89252e7f (2026-11-29).`
   - `Fact: Test programs | a test of the batch path needs 8 or more programs (project_tests_batch_least); a_test_program_reaches_its_package_dependencies covers alone and batched.`

**Something to check:** after my commit, the file `tests/compiler/tests/a_test_program_told_a_declared_crate_is_out_of_reach.nika` changed on disk, and I did not make that change. Whoever owns it should compare it against commit 0da4c43f.
