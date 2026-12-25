1. **Cost:** waiting, not searching. The build and `lower-std` cycle took 28m47s and the test script 38m; pre-push and a second round of checks came on top.
2. **Looked up:** little. The issue named the commit, the pin and the waiting patch. I had to find that `nikaia.lock` files are moved with the pin (32 files with the pin in all), and which `f148143` mentions are dated measurements that stay.
3. **Checks:** `lower-std` fixpoint, clippy, fmt, grammar and neighbouring tests under both settings, packages, examples, `tests/language`, part of `it`, task-block, pre-push.
   - **Wasted:** the first fails-before run (mixed engines, NK1343), `--filter recover` (no such test), a clippy run whose exit code I had not captured, and page-examples run twice.
   - **Not covered:** no test name matches `recover`, and I did not check whether any program covers its new error text. The benches were not run on the new pin.
4. **One change:** `builder.md` should give a pin-move recipe: `sed` over both `Cargo.toml` and all lock files, one cycle, then fails-before with `NIKAIA_SYSROOT` on a copy of HEAD.
5. **Issue lacked:** `complete`
6. **Traps:**
   - `Fact: Probes | After a winnow-grammar pin move, run $NIKAIA_OLD with NIKAIA_SYSROOT on a git archive of HEAD (crates, packages, Cargo.toml, Cargo.lock), or it stops with NK1343 on two engine copies, which is no fails-before proof.`
   - `Fact: Core | nikaia test --filter TEXT exits 1 with "no tests" when no name matches, so read the log before calling it a failure.`
7. **Next builder:**
   - `Fact: Grammar | A pin move touches both Cargo.toml, both Cargo.lock and every nikaia.lock: git grep -l f148143 finds them for the old revision, and sed on rev=OLD#HASH is enough when the engine's dependencies did not change (c3da9256, 2026-12-25).`
   - `Fact: Grammar | nikaia test --both-settings --project tests/compiler --filter grammar ran 181 tests, all green, on winnow-grammar fd0ec50 (c3da9256, 2026-12-25).`
   - `Fact: Grammar | A throw after a cut and the members refusals use Diagnostics::refusal, a throw before a cut uses external; both are in emit_grammar.nika (c3da9256, 2026-12-25).`
