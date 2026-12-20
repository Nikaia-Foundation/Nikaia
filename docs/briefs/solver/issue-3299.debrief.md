1. **Most time:** the `check --bounds` run on `packages/logic/src/sv_sat.nika` (83 s; it reads the whole package). The rest went quickly, because the issue's probe already passed on HEAD's binary.
2. **Looked up:** which commit fixed it, via `git log` on `bounds_*.nika` by topic (73e19c879, under #3259), and how a `.bounds` test is laid out (I copied an existing one). The issue could have named 73e19c879, since it was set `ready` a day after that commit.
3. **Checks run:**
   - the probe with `check --bounds`;
   - the real sv_sat site;
   - `nikaia test --both-settings --filter` with bless, then without;
   - `pre-push`.

   None was wasted. I ran no fails-before check, because no binary from before the fix is saved.
4. **Change that would have saved the most:** when an issue is filed from an older run's Found, the driver could run its probe on HEAD before queuing it. If it already passes, the brief would say "pin only" and name the candidate commit.
5. **What the issue lacked:**
   - `knowledge: Probes | A Found whose cause is a fact selection in bounds_walk.nika is often fixed under another issue's number; git log -400 --oneline -- crates/nikaia-std/src/compiler/bounds_walk.nika finds it faster than --grep.`
   - Otherwise complete: its first *To build* item covered this case.
6. **Traps for the next builder:**
   - `Fact: Core | target/fast/nikaia is often older than HEAD at the start; $NIKAIA_OLD (HEAD's binary) runs probes and tests without a build.`
   - `Fact: Prover | A pin-only bounds test needs no fails-before run when the fixing commit is older than every saved binary in target/bins; say so under Tests:.`
7. **Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/sv_sat.nika measures the whole logic package in 83 s wall (1m47 user), $NIKAIA_OLD at cd8db2ce0, 2026-12-14; sv_sat: 159 indexes, 94 proved; 132 operations, 82 proved.`
   - `Fact: Ledger and bounds proofs | sv_sat.nika's heap_pop site self.place[top as i64] is line 956 at cd8db2ce0 (was 951), proved since 73e19c879.`
