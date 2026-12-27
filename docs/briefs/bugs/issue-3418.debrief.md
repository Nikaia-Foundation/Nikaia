1. **Most cost.** Very little. Finding commit 31d0f5747 (`git log --grep` on `changed_lists`/`mut_args`) settled the issue within three turns. After that, most of the time went into running the probe/test program twice, once in the scratchpad and once under `--both-settings`, at about a minute each.
2. **Looked up.** That 31d0f5747 had fixed the issue under #2816; the brief could have named it. I also had to find the existing test `a_pub_field_handed_to_a_mut_parameter_keeps_a_dependency_types_rule` to reuse as a template, and to check that `TrDeclared::open` no longer counts the list case.
3. **Checks.** I ran:
   - the binary-age check
   - the `pop` variant of the existing test (on the compiler built from the tip)
   - the new test with `--both-settings`
   - pre-push
   - the commit dry run

   None were wasted. The first scratch run and the recording run overlapped. The run against an unfixed compiler was skipped because no saved binary predates the fix.
4. **Change that would have saved most.** The driver could search `git log` for the functions a Found names before filing it, or before writing the brief, and put the commits it finds into the brief. Here `prover_rule_changed_lists` would have led straight to the fix.
5. **What the issue lacked.**
   - The Found came as one line with no probe written out: no manifest, no library code. `broke I5`
   - It gave no commit or binary for the probe it was filed from. `broke I13`
   - **Correction to my report:** its `Issue:` line says the Found was filed after the fix landed. I did not check that: I never compared the filing date with 31d0f5747 (2026-12-06). The claim is unverified.
6. `Fact: Probes | An issue filed from another run's Found may already be fixed under a different issue number; git log -400 --grep on the function names the Found traces finds the fix faster than probing.`
   `Fact: Probes | No binary under target/bins may predate a fix, so a fails-before run of a pinning test needs a build of the pre-fix commit or is reported as not run.`
7. `Fact: Ledger and bounds proofs | A pub field handed to a mut parameter is checked in prover_walk.nika's prover_rule_changed_lists_args (31d0f5747, 2026-12-06). Its tests are a_pub_field_handed_to_a_mut_parameter_keeps_a_dependency_types_rule (fill/push) and a_pub_list_field_shrunk_by_a_mut_parameter_keeps_a_dependency_types_rule (shrink/pop, 17a9f167, 2026-12-12).`
