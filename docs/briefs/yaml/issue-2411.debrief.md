1. **Most time:** the yaml package's first `nikaia test` was killed with exit 137 and no output. After the resume I rebuilt and ran it again, which cost about 10 minutes. Building the bench binary twice took about 3 minutes. Getting the grammar `fold` right took about 5 probes: the init must be a function name, a typed lambda parameter breaks the parser, and a test grammar needs `rule WS = "" -> { }`.
2. **Looked up:** how `benches/yaml` builds and counts `events.off` (its `nikaia.toml`, `RUSTFLAGS`, the input paths). Also the grammar `fold` form; the only examples are in `crates/nikaia/tests/it/fold_lambdas.rs`, not in the spec table.
3. **Checks:** callgrind before and after, comparing output md5s; the yaml package tests; pre-push. Wasted: the killed test run, and an off-by-one `sed` range on `bounds.stdout` that looked like a lost entry.
4. **Change that would save the most:** the brief should give the bench measuring command for yaml issues (build `events.off` with checks off, count `deep.yaml`), plus the note that `bounds.stdout` has to be re-recorded whenever `main.nika`'s line numbers shift.
5. **What the issue lacked:**
   - `broke I5`: no expected result in a form a test can check, because the fix is a cost and the outputs stay the same. The *Done when* asks for a test that fails before the fix, which cannot exist here.
   - `rules-gap`: a cost issue should name its bench command and its baseline figure at HEAD.
   - `knowledge: Probes | a grammar probe needs rule WS = "" -> { } or lowercase rules skip whitespace, newlines included`.
6. **Traps the next builder will meet:**
   - `Fact: Measuring | a yaml cost is counted by building a copy of target/yaml-bench/events with RUSTFLAGS='-C overflow-checks=off' nikaia build and running valgrind --tool=callgrind on target/yaml-bench/inputs/deep.yaml`
   - `Fact: Core | an edit to packages/yaml/src/main.nika that shifts its line numbers fails tests/bounds.nika until bounds.stdout is re-recorded from the test output`
   - `Fact: Probes | a grammar fold(R, init, step) takes init as a function name, not a value or fn { x }, and its step lambda takes untyped parameters, since a typed one breaks the parse`
