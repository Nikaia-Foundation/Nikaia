Result: blocked
Files: none
Commit: none
Body: Nothing built. ADR-prover-array-terms-v1 D8 holds a builder's local to D3's pair rule before each same-type call, but D3's pair rule does not exist in the walk today: the rule kinds in bounds_*.nika are length, index, inner, result, ascending, floor, cap, atmost and capped (grep of `kind == "..."`). There is no `Y[X[p]] == p` kind, no D4 instancing and no D5 hole invariant; only D1 (read terms, `bounds_walk.nika` 6046-6071) and D2 (write carry, 4242) are built. The mechanism D8 extends already exists for `length` rules: `rules_builder` (bounds_rules.nika 1170) finds the builder's local and `rules_at_call` (4477) runs `rules_lengths_hold` before each method of the type on it. Index, inner and ascending rules are kept write by write on every root, so they need no check at the call. D8 therefore means one more branch in `rules_at_call` for the pair kind, plus that kind as a loop candidate in `rules_kept_at_turns`. Neither can be written or tested until #3386 adds the kind, and no test can pin D8 before then. The Found that filed this issue has no snippet to pin.
Pushed: none
Tests: none run (nothing changed); target/fast/nikaia is current with HEAD 5cda19f37 (no crates/ commit newer than the binary)
Gate: green
Deviation: none
Found: none
Needs: #3386; supervisor decision: D8 is an extension of D3's pair rule, which is built under the pair-rule build for the heap (#3386), and #3386 waits on this issue. That is a cycle. Fold D8 into #3386, building D3, D7 and D8 there with sv_sat's builder as part of its Done when, and close this issue as merged; or reorder so #3386 builds D3 first and this issue follows.
Changelog: none
Issue: broke I5: neither the Found nor the comment gives a probe, though the comment says "the probe in Found is the test to pin"; broke I9: the To build lists only the bug lane's reproduce/fix steps, and D8 is a new prover feature whose subject (D3's pair kind, #3386) is not built; it names no dependency on #3386, which itself waits on this issue
Owner: none
Comment: #3386 The pair-rule build for the heap must also carry ADR-prover-array-terms-v1 D8 (run of #3442, 2026-12-07): D3's pair kind does not exist yet, so D8 cannot be built alone. Its place is a pair-kind branch beside `rules_lengths_hold` in `rules_at_call` (bounds_rules.nika 4477) for a `rules_builder` local, plus the pair kind in `rules_kept_at_turns` for the builder's `while v < vars` loop in sv_sat.nika 190-206.
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, / 33G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Needs: #3386
