1. **Most time:** two callgrind runs of `check --bounds scripts/gate.nika` on each of three driver binaries (about 1 minute each), then the perfgate re-run (28 s). Working out that no compiler change since `b0b92e590` touches `check --bounds` cost a few turns.
2. **Looked up:**
   - The `qa-input.txt` path. The brief says `qa-input.txt` is in `docs/briefs/quick/`, and it was.
   - Which binaries exist under `target/bins/`.
   - How perfgate counts, and which commits changed `perf.baseline`.
3. **Checks:**
   - Useful: the perfgate re-run, which settled the question.
   - Partly redundant: the three callgrind runs on the fast-profile binaries. They only showed the three binaries are equal.
   - Not run: pre-push, fmt, clippy. Nothing was changed.
4. **Change:** have the QA brief say that a perf-only red is first re-run with `perfgate --only ROWS` at HEAD (about 30 s) before any bisecting. If it is green, report "not reproducible" and stop.
5. **Issue lacked:** `complete`. The input names the perf rows but not which build the driver measured. That is a rules-gap, not a broke.
6. **Traps:**
   - Fact: Core | The perfgate rows can differ by 10 % or more between the driver's build and a local perf-profile build of the same source, so reproduce with `perfgate --only` first.
   - Fact: Core | The binaries in `target/bins/<sha>` are fast-profile builds. Their callgrind figures do not equal perfgate's, and they are useful only for comparing one binary with another.
7. **Topic facts:** none from a named topic section, but I measured these.
   - Fact: Ledger and bounds proofs | `check --bounds scripts/gate.nika` costs 815.0M Ir under callgrind with the fast-profile driver bins `5d8498a57`, `a199757c9` and `b51c0cef0` (2026-12-21).
   - Fact: Ledger and bounds proofs | Perfgate at HEAD `b51c0cef0` gave `check.gate` 1029803747 and `check.chain` 547810799 (2026-12-21). The `check.chain` baseline of 595717325 is now 8 % above it.
