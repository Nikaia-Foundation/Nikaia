1. **What cost the most:** finding a binary from before the fix for a fails-before run. I listed `target/bins` three times and found it keeps only the last four driver builds, all after 9f29f6a7b. The rest was quick: the probe passed on the first try, and `git log --grep=precondition` found the fixing commit.
2. **What I looked up:** how a test program builds a two-file package (`fs::scratch`, `process::run` on `env::current_exe`). Copying `a_call_into_another_file_proves_the_precondition.nika` settled it. The brief could have named that test as the model, and also noted that the fix had landed under #3272.
3. **Checks:**
   - Run: the probe in both file orders, the new test under `--both-settings` (blessed once, then run again without blessing), pre-push, and the commit dry-run.
   - Wasted: the `ls target/bins` lookups, and the unblessed rerun, which `--both-settings --bless` had already covered.
4. **One change:** the driver should record, for each `Found:`, the commit of the binary that ran the probe. Here, the commit of the fix and the time the Found was written (`git log --since`) would have shown "already fixed" before any probe.
5. **What the issue lacked:**
   - `broke I5`: the Found named no binary or commit for its probe. That probe predated "A call into another file of the package is held to the callee's precondition" (9f29f6a7b, 2026-12-05 17:07), which had already fixed it.
   - `knowledge: Probes | a two-file package probe is written as a test program through fs::scratch and process::run(current_exe, ["build"]), as a_call_into_another_file_proves_the_precondition.nika does`.
6. **Traps the next builder will meet:**
   - `Fact: Core | target/bins keeps only the last few driver binaries, so a fails-before run for a fix older than about a day needs a build of that commit, which a shared checkout cannot afford; say so under Tests:.`
   - `Fact: Core | a duplicate Found filed under another issue's number shows with git log -400 --grep on the topic word (precondition), not on the issue number.`
7. **Work area (Ledger and bounds proofs):**
   - `Fact: Ledger and bounds proofs | a package's cross-file preconditions come from ledger_requires (ledger_items.nika, 9f29f6a7b); they are pinned for both file orders by a_call_into_another_file_proves_the_precondition and a_call_into_a_file_after_main_is_held_to_its_precondition (2026-12-06, 2ea19008).`
