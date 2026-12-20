1. **Most time:** `nikaia check --bounds` on `maps.nika` alone ran over 10 minutes with no output before I killed it. The whole `lower-std --bounds --asserts` takes 5.5 minutes, so that one try was wasted.
2. **Looked up:** the bounds report's line format (`bounds in F: …` and the per-site `checked:` lines), that `proved.nika` refuses an absolute report path, and that `nikaia.proofs` is a hash cache that cannot be diffed per file.
3. **Checks:** two full bounds reports (HEAD, then with my guards), a blame of every unproved site, one prover probe, the build cycle with the `lower-std` fixpoint, the `map` tests, clippy and pre-push. Wasted: the single-file `check --bounds`, plus a third `lower-std` I ran only to confirm the fixpoint.
4. **One change:** the brief for a "proof figure fell" issue should give the fast method: one HEAD `lower-std --bounds --asserts` report, then `git blame` of each unproved site against the range. A per-commit `drive.nika --proved` needs one compiler build per commit.
5. **What the issue lacked:**
   - `rules-gap`: the issue gave no figure at current HEAD, which was already above the target. A rule could ask a "figure fell" issue to state today's figure.
   - `knowledge: Ledger and bounds proofs | unproved sites in one bounds report can be attributed to commits by git-blaming their lines; no per-commit build is needed.`
6. Traps the next builder will meet:
   - `Fact: Ledger and bounds proofs | scripts/proved.nika takes only a report path relative to the working directory; strip the checkout prefix (sed "s#$PWD/##") and put the file below the root.`
   - `Fact: Ledger and bounds proofs | nikaia check --bounds on one compiler file ran over 10 minutes with no output (2026-12-15); measure with the full lower-std --bounds --asserts (5.5 min).`
   - `Fact: Core | maps.nika and emit_seeds.nika lacked nikaia fmt after 074fd9010; another file may too, so commit its format alone first.`
7. For the next builder in this work area:
   - `Fact: Ledger and bounds proofs | measure: target/fast/nikaia lower-std --bounds --asserts > R; nikaia run scripts/proved.nika -- R (relative path)`
   - `Fact: Ledger and bounds proofs | 2026-12-15 e170a33af: 2035/3004 operations (67.7 %), 4390/5355 indexes; at 227568cb5: 2049/3007 (68.1 %), 4395/5354, left 2269.`
   - `Fact: Ledger and bounds proofs | the prover proves at+j and groups[at+j] after a guard 'n < 0 || n > groups.len() - at' (checked 2026-12-15 with check --bounds on a probe).`
