1. **Cost:** little; the run was short. The only real wait was building and running the one `it` filter.
2. **Lookups:** the guard's rule in `crates/nikaia/tests/it/range_spelling.rs` (what it accepts), and the offending test's lines and commit. The input's log tail already named the file and line.
3. **Checks:** the program test in both settings, `it range_spelling::` and `pre-push.nika` all passed and were useful. Clippy was skipped because no Rust changed. The `fmt --help` call I ran was wasted.
4. **One change:** `builder.md` should have whoever adds a `.nika` program run `it range_spelling::` (0.44 s of test time) before committing. That would have prevented this QA run.
5. **Issue gaps:** `complete`.
6. Fact: Core | A `for` head in any `.nika` file, new tests included, is written `0..<n`; the inclusive `a..b` turns `it range_spelling::` red unless the line ends in `// the end included`, so run that filter after adding a `.nika` file with a range loop.
7. Fact: none
