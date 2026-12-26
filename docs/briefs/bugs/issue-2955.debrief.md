1. **Most cost:** the NK2504 step. The first probe showed that letting a test program reach the crate isn't enough. Each build copy (one `project/` alone, or `programs/NAME` in a batch) also needs the package's `contracts/` and a crate `path` made absolute. Finding the three places that write a manifest in `project_tests.nika` took several rounds.
2. **Looked up:** where a test program is checked (`modules_collect_program_test`, and Rust `program_test_open` with `no_foreign()`) and where it is built (`project_tests_program_manifest` / `_toml` / `_prepared`). Also how a Rust crate description is laid out (`contracts/<name>.contracts` plus `.derived` holding the sha256 of lib.rs). The issue named the suspected cause, but not these files or functions.
3. **Checks run:**
   - The probe on develop.
   - The new test on `$NIKAIA_OLD`: it fails there, as it should.
   - The new test with `--both-settings`.
   - The #2686 test, `use_refused_no_dependency_nk1341` and `lsp_diagnostics`.
   - The `modules::` unit tests, clippy, fmt, pre-push, and the `lower-std` fixpoint.

   None was wasted. `lsp_diagnostics` was borderline: I ran it only because I removed `use_refused`'s parameter.
4. **Biggest saving:** a line in the facts saying that a test program's build copy is a separate project. Anything the package keeps beside `nikaia.toml` (`contracts/`, relative `path`s) has to be copied or made absolute in all three manifest writers.
5. **What the issue lacked:**
   - `broke I7`: the cause named only the check side. It didn't say that building and running the program also leaves the crate out (manifest, contracts).
   - `knowledge: Core` | Calling into a Rust crate needs `contracts/<crate>.contracts` and `.derived` beside the manifest; otherwise it fails with NK2504.
6. **Traps the next builder will meet:**
   - `Fact: Core` | `nikaia test` builds each test program in a copy under `target/nikaia-project-tests`, alone or in a batch, with a generated `nikaia.toml`; any package-relative file or path must be carried over in `project_tests.nika`, all three places.
   - `Fact: Core` | A test calling a local Rust crate can describe it by hand: `contracts/<name>.contracts`, plus `<name>.derived` holding the sha256 of the crate's lib.rs.
7. `Fact: none`
