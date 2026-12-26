1. **Most time:** waiting on the touched `it` tests (498 tests, 319 s) and on the regenerate cycle, which I ran a second time for a garbled comment left by run 7's rename. The fails-before check also had to be repeated because `$NIKAIA_OLD` already contained the fix.
2. **Looked up:** how to run a `tests/accepted` project by hand (`nikaia run --project COPY/app`), which `it` modules had the largest changes, and which binaries in `target/bins` really lacked the fix.
3. **Checks:** I ran `lower-std` to its fixpoint, clippy, the new test, `cross_package`, 498 + 35 `it` tests, the `nikaia-compiler` tests, `warnings.nika` and pre-push.
   - **Wasted:** the first fails-before run, one `cross_package` run with wrong arguments, one clippy run whose output I cut at 40 lines, and `warnings.nika` on its own, since pre-push counts warnings too.
   - **Not checked:** ef99e177 was never built alone, only together with f2b3fd17.
4. **One change:** the driver should copy a binary to `target/bins/<sha>` only from a clean tree, or the brief should tell a run that starts on a dirty tree to `cmp` `$NIKAIA_OLD` with `target/fast/nikaia` first.
5. **Issue:** `complete`; the hand-over comment named the step, the limit and the drafts.
   - `knowledge: Core | $NIKAIA_OLD can be a build of the lane's uncommitted tree when a run starts with changes already in it.`
6. **Traps:**
   - `Fact: Core | Before a fails-before run, cmp $NIKAIA_OLD with target/fast/nikaia; if they are the same, use an older target/bins/<sha>/nikaia and check that it fails with the defect's own error, not an unrelated one.`
   - `Fact: Core | A tests/accepted project is run by hand from a copy with nikaia run --project COPY/app; "nikaia run ." answers ". is not there".`
7. **For the next builder in this area:**
   - `Fact: Self-hosting, checker and contracts | LedgerOps is gone: use ledger::read, ledger_text::{ledger_text, derived_text, description_text}, ledger_ops::absorb_into and nikaia::contracts::infer* (f2b3fd17, 2026-12-26).`
   - `Fact: Self-hosting, checker and contracts | The check cut (check/core.rs, host.rs, mod.rs) starts from the drafts in docs/briefs/selfhosting/issue-4183-checkcut/, after the supervisor's merge of develop.`
   - `Fact: Self-hosting, checker and contracts | tools/self-hosting.nika -- --share printed 92.9 % on 2026-12-26 (run 8, tree of f2b3fd17), and that commit made crates/nikaia/src 161 lines shorter.`
