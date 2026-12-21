1. **Most time:** waiting on builds. That was the package's test builds (several minutes each), two `lower-std` cycles and a foreground `nikaia check src/sv_bv.nika`, which outlived the session and cut the first run. Turns were few: the code itself was small.
2. **Looked up:** how the package tests run (`nikaia test --filter` in `packages/logic`), which ledgers a package commit carries (`nikaia.derived`, `nikaia.proofs`, `nikaia.contracts`), and whether `nikaia.lock` belongs in the commit. All three came from reading the previous commit's file list. Also the semantics of `choice(c, then, else)` and the `BigInt` API (`narrow`, `div_rem`). ADR-solver-bv-v1 D4 was enough.
3. **Checks run:** package filter tests with `--bless`, a fails-before run on a `git archive` copy of HEAD's package, `lower-std` plus build plus `lower-std` (twice), `nikaia fmt`, `pre-push` (three times). Wasted: the first `pre-push`, red because `nikaia.derived` went stale after I ran `fmt` once the tests had already run. Also the cut foreground `check`.
4. **One change:** a builder.md line for `packages/logic` work. Format first, then test, then run `nikaia build` in the package to write the ledgers. Commit `contracts`/`proofs`/`derived` but not a `nikaia.lock` that a test run changed. Run all package commands in the background.
5. **What the issue lacked:**
   - `knowledge: Core | a packages/logic change needs nikaia build in the package after the last edit, or pre-push's derived check is red`
   - `knowledge: Core | nikaia test in packages/logic rewrites nikaia.lock with test-only dependencies, which stay out of the commit`
   - Otherwise complete: the tests, the files, the 1 000-line limit and the ADR were all named.
6. **Traps:**
   - `Fact: Tests and the gate | a package's own test programs (packages/logic/tests/*.nika) run with nikaia test --filter NAME --bless from the package directory, and a fails-before run is the same command on a git archive copy of HEAD's package with the new test copied in`
   - `Fact: Core | nikaia check on a single file of packages/logic builds the whole package and can run past the tool timeout, so run it in the background`
7. **Bit-vector solver area (packages/logic, sv_bv):**
   - `Fact: Bit-vector solver | circuits live in packages/logic/src/sv_bv.nika (937 lines after 12807ec48, 2026-12-20) and the word semantics in sv_bv_eval.nika, whose package tests compare the two on every assignment at widths 1 to 4 through sv_bv_eval_test_agree`
   - `Fact: Bit-vector solver | a new operation is a branch of SvSmtReader::bv_operation that spends its bits through bv_spend, plus a name in its known list, plus a branch of sv_bv_eval_words`
   - `Fact: Bit-vector solver | test programs print logic::sv_line_stats results, where proved means an unsat whose log was checked and refuted means a sat whose model was checked on words`
