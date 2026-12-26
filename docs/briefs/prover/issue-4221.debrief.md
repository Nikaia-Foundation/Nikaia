1. **Most cost:** the measurement. Wall-time runs of 1–4 min each, run serially so they would not compete for CPU: old/new, then with `--unproved-checks=warn`, then a temporary build with the opened walk off to get the closed-only time, then a seeded book, then `lower-std --bounds` twice because of load noise. Second was the test: I blessed it with `check` before finding that `check` never writes `nikaia.proofs`.
2. **Looked up:** where the book gets written (`project::write_proofs`, called only from a lowering's `write_ledgers`); that a Nikaia library is `[build] artifact = "rust-library"`; that `lower-std --bounds` writes nothing (`sysroot::bounds_tools`), so the old binary can run it in the shared checkout; and `--unproved-checks=warn` as a CLI flag.
3. **Checks run:** the new test with `--both-settings`, the 8 `NK1316`/opened-row tests, clippy, fmt, the bounds unit tests (0 matched: wasted), `pre-push` (all skipped, nothing staged: wasted), `ledgers --refresh`, and `lower-std --bounds` old against new. The first `lower-std` timing pair was wasted on noise.
4. **One change:** the brief should say how "today's 147 s" was split out of the total (closed-only baseline? which command?). I had to invent the subtraction method and build a throwaway binary for it.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue that sets a speed target to give the method its figure came from, or whether that figure assumes a refreshed book.
   - `broke I5`: "a fifth of 147 s" names no property for the unseeded case. Seeded it is about 3 %, unseeded 44 %; the issue does not say which one counts.
   - `knowledge: Ledger and bounds proofs | the --bounds report's opened walk ran through loops while NK1316's did not, so sharing one walk drops loop-only opened report rows (4 in logic's sv_simplex.nika).`
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | nikaia check never writes nikaia.proofs; only a lowering (nikaia build, a rust-library package) does, so a test of book contents must build.`
   - `Fact: Ledger and bounds proofs | a change to which walks ask in the book makes plain builds write new entries, so run scripts/ledgers.nika -- --refresh and commit the stale books (logic, yaml, benches/lowering).`
7. **For the next builder in Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | measure: git archive 5004c9db8 packages/logic, then NIKAIA_NO_CACHE=1 XDG_CACHE_HOME=<empty> nikaia check --bounds src/sv_simplex.nika.`
   - `Fact: Ledger and bounds proofs | 2026-12-20, c7d898cea vs bbc71adfc: total 239 s -> 136 s on the 5004c9db8 book, 62 s with the refreshed book; closed walk alone 56-57 s; opened walks about 183 s -> 80 s unseeded, about 5 s seeded.`
   - `Fact: Ledger and bounds proofs | 2026-12-20, c7d898cea: lower-std --bounds output byte-identical to bbc71adfc (9304 lines), wall 190 s vs 194 s.`
   - `Fact: Ledger and bounds proofs | files: proven_opened and its per-unit memo in crates/nikaia/src/bounds.rs, bp_opened_reached and the opened-found/opened-proven phases in bounds_proven.nika.`
