1. **Most cost:** the whole `it` test binary (`cargo test --test it`, which the facts ask for after a parser change). It filled the shared disk, about 6.5 GB free, twice. It lost its output both times, and I had to delete `target/nikaia-project-tests` twice. The code change itself took one build cycle.
2. **Looked up:** every place that matches on `Pattern::Fold` or builds a `FoldSpec`, across about eight `.nika` files. I also had to find that the parser's `called` rule already reads `(values; options)`, and that `emit_pattern_call` and `grammar_call` can be reused. A list of the files that touch `FoldSpec` would have saved about five greps.
3. **Checks run:**
   - Useful: the old-binary probe (shows the refusal), the build cycle, the new test with `--both-settings`, the grammar/fold filters in `tests/compiler` (127 passed), the `it` filters for grammar, fold and parse (178 passed), clippy, pre-push.
   - Wasted: the two whole-`it` runs, which ran out of disk.
4. **One change:** builder.md should say that a parser change runs the `it` tests with filters (grammar, parse and the area) when less than about 15 GB is free. Today the facts say "whole `it` binary" without a disk caveat.
5. **What the issue lacked:**
   - `rules-gap`: the issue named the parser, checker and emitter, but not the numbering (`node_numbers.nika`) or the bounds scan (`bounds_derived.nika`). Both have to carry a new field of `FoldSpec`, and no rule asks for the full list of a type's users.
   - `knowledge: Core | FoldSpec is declared in ast.nika and used from Rust only through its lowered form, so a new field means a lower-std cycle plus the parser's constructors.`
   - The rest was complete: the cause (traced) and the probe were right.
6. **Traps:**
   - `Fact: Tests and the gate | The whole it binary needs well over 6 GB of free disk; on a full shared disk, run it with filters (-- grammar parse ...) and say so under Tests.`
   - `Fact: Core | lower-std rewrites nikaia.proofs when a checked .nika changes; commit it with the change.`
7. `Fact: none`
