1. **What cost the most:** the two `lower-std` and build cycles. The second one was needed only because pre-push's `walk-version` step asked for a `WALK_VERSION` raise after the first cycle had already run.
2. **What I looked up:** that #3634 had already landed the dividend shape (commit b6fa87653) and its test. I also had to find the `divided` set in `derived_claims`, and the `WALK_VERSION` rule in `bounds_proven.nika`.
3. **Checks:**
   - Useful: the probe on `$NIKAIA_OLD`, the known test before and after the fix, the 10 `.bounds` tests with `>>`, pre-push's expectations, walk-version and fmt.
   - Wasted: the first cycle, which had to run again once the walk version was raised.
4. **One change that saves the most:** the brief or builder.md should say that a change to a `bounds_*.nika` walk file raises `WALK_VERSION` in `bounds_proven.nika`, edited before the first cycle.
5. **What the issue lacked:**
   - `broke I13`: the decision comment does not say that the Found's division shape was already fixed under #3634. The issue's own *To build* asks to check for that, but the comment was written after the fix and ignores it.
   - `knowledge: Ledger and bounds proofs | The dividend proposal lives in derived_claims (bounds_derived.nika), in the divided set gated by derived_positive_literal.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | A change to a bounds walk file (bounds_derived.nika and the like) fails pre-push walk-version unless WALK_VERSION in bounds_proven.nika is raised (y for proving more, x otherwise), so edit it before the first lower-std cycle.`
   - `Fact: Core | nikaia test --details works only with --known; a plain test failure already prints the expected/reported diff.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | check --bounds benches/game/spectral-norm/speed.nika derives den: 0 <= i, 0 <= j and lists no / 2 row (2026-12-20, 88ac98d63).`
   - `Fact: Ledger and bounds proofs | a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again fail on develop's binary at 725ebb8ac (2026-12-20).`
