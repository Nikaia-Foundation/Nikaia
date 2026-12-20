1. **Most cost:** the four bit-vector package tests were already failing. Proving they also fail on HEAD needed a second full package build (about 1.5 min) from a `git archive` copy. The rest was the wait for the lower-std/build cycle, and a commit that `commit.nika` refused because `lowered.rs` was not listed.
2. **Looked up:** I had to find out that the logic package is lowered into the compiler (`lowered/logic/`), so every change needs a lower-std cycle. I also had to learn that an indexed operator like `(_ extract i j)` reaches the reader as a list in head position, which `application` rejected; that BigInt has no bitwise methods; and that the in-file `test` blocks run through `nikaia test --filter` in `packages/logic`.
3. **Checks:** package tests by filter, the whole package once (132), `solver_` in tests/compiler (8), the lower-std fixpoint plus a no-op build, clippy, pre-push, and one mutation run. None was wasted. The HEAD-copy run was necessary only because nothing told me the red was already known.
4. **One change:** builder.md should say that `commit.nika` takes changed `lowered/` files only together with `lowered.rs`. Steps of one issue that share lowered output therefore go in one commit, or are planned that way from the start.
5. **Issue:**
   - `broke I9`: "announced to the solver lane before" asks for a step a builder without GitHub cannot do.
   - `rules-gap`: "commit after each step" conflicts with the lowered digest, which ties all steps to one commit.
   - `knowledge: Core | packages/logic is lowered into crates/nikaia-compiler/src/lowered/logic/, so a logic change needs the lower-std cycle and commits the lowered files with lowered.rs`.
   - `knowledge: Measuring | none`.
6. **Traps:**
   - `Fact: Tests and the gate | packages/logic in-file tests run with nikaia test --filter 'TEST NAME TEXT' from packages/logic; a filter must match the test's text exactly ("agree" does not match "agrees")`.
   - `Fact: Core | commit.nika refuses a commit with lowered/ files but without crates/nikaia-compiler/src/lowered.rs (LOWERED_DIGEST), so the steps of one cycle commit together`.
   - `Fact: Core | a nikaia test run in packages/logic rewrites its nikaia.contracts, .derived, .lock and .proofs and tests/compiler/nikaia.lock; commit the package's ledgers with the source and leave tests/compiler's lock alone`.
7. **Next builder in this area (bit-vectors, no topic section yet):**
   - `Fact: Solver bit-vectors | the circuits are in packages/logic/src/sv_bv.nika (bv_operation, bv_indexed_operation), the word semantics in sv_bv_eval.nika (sv_bv_eval_apply, sv_bv_eval_words, sv_bv_eval_indexed), and indexed heads enter at SvSmtReader::indexed_application in sv_smtlib.nika`.
   - `Fact: Solver bit-vectors | sv_bv_eval_test_agree(w, body) checks a circuit against the words on every assignment of x, y and b; the whole logic package ran 132 tests ok (2026-12-20, dd724c800), and one filtered run took about 80 s wall`.
