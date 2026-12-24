1. **Cost:** nothing much. It was a short run of about eight tool calls; the most time went into the build and the pre-push rerun, after gzip's ledgers turned `derived` red.
2. **Lookups:** the rule that an inclusive `for` head must end in `// the end included` (read from `crates/nikaia/tests/it/range_spelling.rs`).
3. **Checks:** `range_spelling::`, the one program test, the gzip package tests, `fmt` on copies and pre-push twice. Only the first pre-push was partly avoidable: building gzip and staging its ledgers beforehand would have saved the second. I did not check whether later short-check steps, after the failed `cargo test --test it`, were also red.
4. **One change:** the QA brief should say that a red step stops the later ones, and name the commands to run them.
5. **Issue lacked:**
   - `knowledge: Core | a bare a..b in any .nika for head needs // the end included, or it range_spelling:: turns red.`
6. **Traps:**
   - `Fact: Core | Every for head with a bare .. in any .nika file (packages and tests too) must end in // the end included, checked by cargo test --test it -- range_spelling::.`
   - `Fact: Core | Editing a package's .nika, even a comment, makes its nikaia.derived and nikaia.lock stale: run nikaia build in the package and commit both with the source.`
7. `Fact: none`
