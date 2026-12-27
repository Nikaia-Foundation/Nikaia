1. **Most time:** the `check --bounds` run over `packages/logic` took about 55 s, since it checks the whole package. Apart from that the run was short: the test's own history pointed straight at the fixing commit.
2. **Looked up:** which commit came after the #3454 run, and whether it touched the issue's test. Running `git log` on the test file found it in one step. The brief could have pointed to that commit's test diff.
3. **Checks run:** the binary's age against HEAD, the inline-only probe (`check --bounds` on a trimmed copy of the test), and `check --bounds` on sv_sat. None was wasted. No fails-before run: I took the fixing commit's own `.bounds` diff as that evidence.
4. **Change that would have saved the most:** when the driver files a Found, it should run `git log` on the files the probe names, from the Found's binary up to the tip, and list the commits in the issue. "Maybe already fixed" would then be visible at a glance.
5. **What the issue lacked:**
   - `broke I5`: the probe was an edit recipe ("rename Loose's methods"), not a snippet written out. By the time I ran it, the test had already been renamed by the fix.
   - `knowledge: Prover | a test whose .asserts lists a derived claim "proved at the calls on lines N" pins each listed call shape, so it can pin a fix with no new test.`
6. **Traps for the next builder:**
   - `Fact: Probes | a Found that cites an existing test file may find the test already rewritten by the fix, so run git log -- that test first.`
   - `Fact: Core | "Fixes: none" is forbidden, so a run with nothing to commit leaves the Fixes line out of its report.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | target/fast/nikaia check --bounds packages/logic/src/sv_sat.nika checks the whole logic package in 55 s wall (2026-12-15, HEAD 3c6f86cad), and heap_up's derived claim is proved at sv_sat lines 921 and 946.`
