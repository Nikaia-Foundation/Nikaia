1. **Cost:** waiting on builds and tests: four `lower-std`/build cycles, one lost to `for c in text` (checker accepts, rustc refuses) and one to a clippy lint in a lowered file. Next came reading winnow-grammar's source to learn how frames are pushed.
2. **Looked up:** whether the Cut numbering was upstream (it was on no branch); the old j6/j8 briefs and patch, found only in git history; `copied_for`, `emit_members_rules`, `parse_failed`; the lexical-rule naming (`NIKAIA_HERE`).
3. **Checks:** grammar, toml and typed tests, `it` filters, clippy, fmt, warnings, unproved, pre-push, and the probe on a scratch sysroot with the patched engine. Wasted: the first clippy came after the test round, so grammar tests ran again; one wait loop hit the 10-minute limit.
4. **One change:** the brief should check an external pin before queueing: "e9de602c is not on winnow-grammar `main`; port the patch from ca6c8c0108 as a pull request first".
5. **Issue lacked:**
   - `wrong I7`: it treats e9de602c as about to be pushed; it never was.
   - `rules-gap`: a dependency in another repository needs its pull request and state named.
   - `rules-gap`: the ruled-out path (j6 run 1) and the patch's location (commit ca6c8c0108) were not named.
   - `knowledge: Lowering | A generated grammar rule with a lower-case name skips WS at its start, so a wrapper rule needs an upper-case name.`
6. **Traps:**
   - `Fact: Lowering | A new field in a runtime struct that grammar.rs fills breaks the old binary's lower-std (NK1127); run it with NIKAIA_SYSROOT=<HEAD copy>/crates and --sysroot <checkout>/crates.`
   - `Fact: Core | Run clippy right after the first build when a runtime .nika changed: nikaia-std refused redundant_field_names in a lowered file.`
   - `Fact: Tests and the gate | nikaia test rewrites the toolchain line of nikaia.lock files when the local rustc differs; restore them before the commit.`
7. **Same area next:**
   - `Fact: Grammar errors | The path and the in lines are made in runtime/parse_error.nika (value_path, said_of_the_value) from the marker rules emit_grammar.nika writes.`
   - `Fact: Grammar errors | To try an unmerged engine, copy crates, packages, Cargo.toml and Cargo.lock, point both winnow-grammar pins at a local path and set NIKAIA_SYSROOT to the copy's crates.`
   - `Fact: Grammar errors | An error recorded by ParseContext::keep has no item numbers of outer repetitions: [[1,2],[3,x]] prints "at $" (2026-12-27, aef190af9b, also with winnow-grammar pull request 102).`
