Result: partial
Pushed: none (nothing committed in Nikaia; winnow-grammar commit bcb8e5b on branch fixed-run-head of the scratch clone, as docs/briefs/performance/issue-3343.winnow.patch)
Tests: winnow-grammar cargo test --workspace and clippy --all-targets green with the change; tests/fixed_run_test.rs now runs every string again with a 64-byte tail so both copies of a run are taken; examples/1brc.nika 16 units 1 M rows patched against pristine-patched winnow-grammar 43857535: optimized 199.9 -> 193.1 Ir/row (mispredicts 1.125 -> 1.122), safe 202.9 -> 196.1 (1.13 -> 1.25), same output in both; fixed_profile (new compare-perf case, release only, net of `none`, 200k rows): tenths 21.30M -> 19.10M, dates 23.60M -> 18.80M
Gate: green
Deviation: To build 1 measured with fixed_profile alone, not the whole compare-perf.sh: its first run filled the shared disk (439 MB left, "No space left on device" building target-cgu1), so cgu1 and the other profiles are not compared yet
Found: none
Needs: supervisor to push winnow-grammar branch fixed-run-head (patch docs/briefs/performance/issue-3343.winnow.patch on 43857535) to keywan-ghadami/winnow-grammar, open the PR with a full compare-perf.sh run, and decide whether -6.8 Ir/row meets #3343's "at least 8" (all length tests but one are gone); then To build 3 (pin, brc.sh, README)
Changelog: none in Nikaia yet; winnow-grammar: "A fixed-width run reads its first bytes as an array (ADR 24 §8e)": a run of §8 elements at most 64 bytes wide is generated twice, over a &[u8; W] head (one length test, LLVM drops the per-index tests, the advance inside the copy drops its byte-before test) and over the slice as before
Issue: wrong I7: the length tests are fixed.rs's per-element `__fixed_b.get(at)` in the §8 indexed run (TENTHS already taken in by §8d), not rt::digit/lit_byte/dec; and the 8 Ir/row target is out of reach this way: the old line had exactly 7 tests (je, cmp $1, five cmp;jae), one stays (cmp $6; ja), 6 branches a row went for 6.8 Ir. Also broke I9: steps 2-3 need push access to winnow-grammar
Owner: none
Comment: #3343 winnow-grammar change ready as patch docs/briefs/performance/issue-3343.winnow.patch (ADR 24 §8e, two-copy first_chunk head): 1brc.nika 16 units opt 199.9->193.1, safe 202.9->196.1 Ir/row, same output; the safe build's mispredicts rose 1.13->1.25 from layout (memchr Two::find_raw_avx2 now inlined into FindBytes2::find_far, a map-lookup jae), not from the run
Friction: the proxy refused pushing to keywan-ghadami/winnow-grammar; nikaia build runs cargo from where_tools_start(), so a project .cargo/config.toml [patch] is ignored (worked around with a private CARGO_HOME); an empty `optimization` is the optimized build, which cost one wasted safe measurement; compare-perf.sh's four release trees in /tmp filled the shared disk
Disk freed: 5.4G (scratch targets, compare-perf tmp); target/nikaia-project-tests 2.9G, / 5.7G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: accepted; the issue belongs to the 1brc lane (label 1brc), the winnow-grammar patch (issue-3343.winnow.patch) and To build 3 go to that lane and the owner, nothing more is run here
