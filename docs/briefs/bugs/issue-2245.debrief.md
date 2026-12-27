1. **Most cost:** I had to build twice. The first build showed that `grammar_stream_counted` uses a bare `n:i64`, which Part II 10.8 does not list. I also had to find every grammar in the tree (134 files plus 19 tests whose names lack "grammar"), and an early wait by polling with `tail --pid` overran its timeout.
2. **Looked up:**
   - the backend's own built-in names (winnow-grammar `validator.rs`);
   - where `nearest_name` lives, and that it needed `sync`;
   - that `tests/errors/E2.nika` is checked by a parse-only harness.

   A list of the backend's built-ins next to Part II 10.8 would have saved most of this.
3. **Checks run:**
   - lower-std, build and fixpoint;
   - the new test with `--both-settings`, and the fails-before run with `$NIKAIA_OLD`;
   - `--filter grammar` (98 tests) and the 19 other grammar tests;
   - a `nikaia check` scan of every grammar outside tests/compiler;
   - pre-push.

   None was wasted. My first fails-before attempts used `check` and `run` on a test program, and both say nothing; only `nikaia test` shows the failure.
4. **One change:** builder.md should say that a test program's fails-before run is `$NIKAIA_OLD test --project tests/compiler --filter NAME`. `check` and `run` give no output for it.
5. **What the issue lacked:**
   - `rules-gap`: it did not say that the backend takes more names than Part II 10.8 lists (bare number types such as `i64`) or that a test in the tree uses one.
   - `knowledge: Core | tests/errors/*.nika are only parsed (EXPECTED.txt "(parses)"), so a new check refusing one of them changes no expected output.`
6. **Facts:**
   - `Fact: Core | A test program in tests/compiler/tests is run against the old compiler with "$NIKAIA_OLD test --project tests/compiler --filter NAME"; "nikaia run FILE" refuses a file that is not the entry point, and "nikaia check" passes a program the generated parser later fails on.`
   - `Fact: Lowering | A sync checker function (grammar_values) can only call sync helpers; nearest_name in check_words.nika had to be marked sync before it could be called there.`
7. `Fact: none`
