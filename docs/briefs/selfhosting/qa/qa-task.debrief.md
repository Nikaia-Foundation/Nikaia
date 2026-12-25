**(1) Cost.** Nothing large: the run was short and used about $0.15. The single largest block was the test and build calls.

**(2) Look-ups.** Only the guard's rule in `range_spelling.rs`, to see which spellings it accepts. The input already named the file and line.

**(3) Checks.** I ran the program test with `--both-settings`, `range_spelling`, `nikaia fmt`, `cargo fmt --all`, the warnings census and pre-push. `cargo fmt --all` and the `cargo build` were wasted, since no Rust or compiler source changed.

**(4) One change.** `builder.md` should have a builder run `cargo test --profile fast -p nikaia --test it -- range_spelling::` whenever it adds or changes a `.nika` file. It took 0.35 s here once built, and would have caught this red before the driver did.

**(5) Issue.** `complete`: the QA input held the failing test, file and line.

**(6)**
Fact: Core | `a..b` includes `b`, and `range_spelling` fails any `for` head in a `.nika` with a bare `..`, so write `0..<n` (or end the line with `// the end included`) and run `--test it -- range_spelling::` after adding a test program.

**(7)**
Fact: none
