1. **Cost:** very little. The largest single read was the 209-line `qa-input.txt`, mostly the list of unpushed commits; the failing assertion itself named the file and line.
2. **Looked up:** only the guard's code in `crates/nikaia/tests/it/range_spelling.rs`, and which commit added the test. Nothing the brief needed to hand me.
3. **Checks:** the changed program with `--both-settings`, `range_spelling::`, `pre-push.nika` and the commit dry run were useful. `cargo fmt --all` was wasted, as no Rust changed.
4. **One change:** `builder.md` should tell builders to run `range_spelling::` after adding a `.nika` file. The unpushed log shows an earlier commit, 8c3c919335, fixing the same kind of miss.
5. **Issue lacked:** `complete`. One thing I noticed but did not check: the fixed test's header still begins "Known defect:", although the program passes.
6. `Fact: Core | A new .nika file with a ".." range in a for head turns it::range_spelling red, so write "a..<b" (end excluded) and run cargo test --profile fast -p nikaia --test it -- range_spelling:: after adding one.`
7. `Fact: none`
