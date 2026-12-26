1. **Most time:** three background waits: the bootstrap cycle (two builds, two `lower-std`), the test script (clippy alone took 1m49s, `c_library::` 58 s) and pre-push with 990 expectation tests. Few turns were lost.
2. **Looked up:** where `symbol_prefix` is called and how its refusal is mapped (`project.rs`, `Settings::of`), whether Part III lists `scalar` methods (it does not), what is left of the `project_members.nika` loop, and #1185's commit as the pattern.
3. **Checks:** build, `lower-std` fixpoint, two new tests on the old and new binary, `std_contracts`, `c_library::`, `project::` unit tests, clippy, pre-push. Wasted: `cargo test -p nikaia-compiler --lib project_` ran 0 tests; `std_contracts` ran again in pre-push; the old-binary run of the `chain` test could only pass.
4. **One change:** in `builder.md`'s cycle, give the two-phase order for a new `std.contracts` entry the compiler's own `.nika` uses: build, `lower-std`, switch the Rust caller, build, `lower-std`.
5. **Issue lacked:**
   - `wrong I7`: it names a Part III section on `Seq` methods that does not exist, and `project_members.nika` at its old path.
   - `wrong I7`: the title and probe still show `chain` as missing; only the state note at the end corrects it.
   - `knowledge: Lowering | A std.contracts entry for a method Rust has under the same name needs no specification text, its comment in the file is the description (as #1185 did).`
6. **Traps:**
   - `Fact: Core | nikaia test and the c_library tests can rewrite the toolchain line of tests/compiler/nikaia.lock and examples/c-library/nikaia.lock when the container's rustc differs from the recorded one; check the diff and restore those two files before committing.`
   - `Fact: Lowering | When a Rust function moves to Nikaia and needs a new std.contracts entry, change its Rust caller only after the first lower-std with the rebuilt binary, since the lowered function does not exist before that.`
   - `Fact: Scripts | scripts/probe.nika --file takes only a relative path below the working directory, so a probe in /tmp is refused; copy it under target/.`
7. `Fact: none`
