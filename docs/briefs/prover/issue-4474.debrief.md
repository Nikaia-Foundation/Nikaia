1. **Most time:** the two cold `lower-std` runs for the before and after laps (about 5 minutes each) and the build cycle. The code change itself was one line.
2. **Looked up:** how to get the logic package's lap out of `NIKAIA_LOWER_TIMES=1` output. The lines carry no package name, so I matched the 2nd `ledger panics` block to logic by the file names (`sv_*.nika`) that follow it. I also checked in `panics.rs` that the found results are stored by file number, so the order cannot change them.
3. **Checks:**
   - Run: cold before/after `lower-std` against a `git archive` copy, a tree diff of their outputs, a fixpoint rebuild, the one test naming `package_plan`, and `pre-push`.
   - Wasted: none, although `pre-push` spent time on page and expectation steps this change did not need.
4. **One change:** the issue's *Done when* asks for "the bounds lap", but no such lap exists. It should say "the 2nd `ledger panics` line of a cold `NIKAIA_LOWER_TIMES=1` run (the logic package)".
5. **What the issue lacked:**
   - `rules-gap`: the issue names a lap without the exact log line or command that prints it.
   - `knowledge: Ledger and bounds proofs | NIKAIA_LOWER_TIMES=1 prints no lap for the finding step alone; the logic package is the 2nd "ledger panics" line, and it covers finding plus proofs.`
6. Trap for the next builder:
   - `Fact: Ledger and bounds proofs | develop's committed nikaia.proofs can be out of date (at 7918761d2 HEAD's own binary rewrote 48 lines), so compare a change's proofs with a lowering of a HEAD copy, never with the committed file.`
7. For the next builder in this area:
   - `Fact: Ledger and bounds proofs | A before/after figure: git archive HEAD crates packages Cargo.toml Cargo.lock into a scratch dir, then NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<new> BIN lower-std --sysroot DIR/crates, and diff -rq DIR/crates crates afterwards to prove the outputs are the same.`
   - `Fact: Ledger and bounds proofs | Cold "ledger panics", 4 cores, 2026-12-21, one run each: logic 44.3 s at 7918761d2 and 35.4 s at 79c56776; compiler 56.7/57.0 s and 55.6/55.9 s; whole lower-std real time 4m54 and 4m44.`
