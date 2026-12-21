Result: blocked
Pushed: none
Tests: none run (nothing changed); probe of item 1's shape on HEAD (94f0ab20f): `pub fn f(n: i64) -> i64 { assert(0 <= n && n < 8)  return n * 2 }` and `pub fn g(xs: Array[i64, 16], k: i64) -> i64 { assert(0 <= k && k < 8)  return xs[f(k)] }`, `check --bounds` gives `8  xs[f(k)]  proved` already today
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: how the walk's non-ask outputs become ports. #4140's record (BoundsWalk.asked) holds only the solver asks; a body's results are not read off asks but computed by the walk itself: BoundsReturns' twelve kinds (below, at_least, at_most, within, under, scaled, alike, filled, fixed, lengths, reaches, range; bounding_returns_found and bounding_returns_round, bounds_walk.nika 18184-18589, 19253-19286) and the field ranges (walk.written, walk.assumed_ends, bounds_rounds_settled 893-994) are interval and end-list arithmetic over Ranges, and a callee's return enters as a Range the walk derives further facts from, so the asks' terms change with an input and cannot be substituted. A fact program per D1 needs those computations in a symbolic form with ports, a design (which kinds first, the program's IR, its relation to the answers cache) that ADR-prover-graph-v1 D1 leaves open; decide it and split items 1-3 by output kind
Changelog: none
Issue: broke I5: item 1's test snippet `fn f(n: i64) -> i64 requires 0 <= n < 8 { ... }` does not parse (`Expected { here, but found requires`), and in the assert form the site is proved already today, so the test cannot fail before; rules-gap: items 1-3 are a rewrite of the walk's result computation (twelve return kinds plus field ranges), more than one run, and the issue names no IR for the ports
Owner: none
Comment: #4041 Run 7 (2026-12-19, 94f0ab20f, after #4140): the ask record covers the solver asks only; the walk's outputs (BoundsReturns' twelve kinds, field Ranges and ends) are interval and end-list arithmetic outside the record, and a callee's return enters as a Range that further facts are derived from, so a program cannot be run by substituting port facts into recorded asks. Needs a decided IR for these computations and a split of items 1-3 by output kind (range first: bounding_returns_ranged), before a builder can start.
Friction: none
Disk freed: none (nothing built); target/nikaia-project-tests 580M, / 41G free of 252G, no new cache entry
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4212
