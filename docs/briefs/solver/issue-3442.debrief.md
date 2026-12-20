1. **Most time:** making sure D3's pair rule really isn't built. It took the ADR, the outline of `bounds_rules.nika`, `rules_at_call` and a grep of every rule kind. I had to rule out that `rules_paired` was that rule; it is only #1642's list of fields named in one statement, used for `cap` candidates.
2. **Looked up:** where ADR D8 stands (lines 221-240), and that D1 and D2 are built (`bounds_walk.nika` 4242, 6046-6071) while D3-D5 are not. Also how builder locals are handled today (`rules_builder`, and `rules_lengths_hold` in `rules_at_call`). The brief could have said "D3 is not built; #3386 is open and waits on this issue".
3. **Checks:** whether the binary predates HEAD, the git log for #3442, #3386 and #3441, #3386's report and debrief, and the kind grep. None were wasted. There was nothing to probe or test.
4. **One change:** when the driver queues an issue whose decision extends an unbuilt part of the same ADR (D8 on D3), it should check that the earlier part's issue is closed, or show that the two issues wait on each other, before starting a builder.
5. **What the issue lacked:**
   - broke I5: the Found has no snippet, though the comment says "the probe in Found is the test to pin".
   - broke I9: the To build is the bug lane's reproduce/fix template, but this is a feature build whose subject (D3's pair kind) doesn't exist.
   - rules-gap: no rule asks an issue to name the issue it depends on when that issue waits on it in turn (#3386 ↔ #3442).
6. **Traps:**
   - Fact: Prover | ADR-prover-array-terms-v1 has D1 (read terms) and D2 (write carry) built, but not D3-D5: there is no pair rule kind, and `rules_paired` is #1642's statement pairs for `cap`, not D3.
   - Fact: Prover | A builder's local (`rules_builder`) is held only to `length` rules before a method call (`rules_lengths_hold` in `rules_at_call`); index, inner and ascending rules are kept write by write on every root.
7. **For the next builder here:**
   - Fact: Ledger and bounds proofs | D8 belongs as a pair-kind branch beside `rules_lengths_hold` in `rules_at_call` (bounds_rules.nika 4477), plus the pair kind in `rules_kept_at_turns`, for sv_sat.nika's builder loop at lines 190-206 (2026-12-07, 5cda19f37).
