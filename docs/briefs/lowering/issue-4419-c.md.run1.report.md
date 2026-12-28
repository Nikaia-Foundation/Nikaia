Result: blocked
Pushed: none
Tests: probes only (draft from wip/4419-resume 046185a1e plus an ask trace, both since reverse-applied): packages/logic `check --bounds src/sv_simplex.nika`, cold, no nikaia.proofs: loop.body on 42189 vs off 43264 (-2.5 %), walk.ask 778448 vs 780674, 195 resumes vs 247 rewalks; with HEAD's book on is worse: loop.body 32675 vs 26150 (book keys are fresh-name sensitive, so the new walk order misses); report output identical in both
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: resume from a trial's first-skip snapshot is not exact, and even inexact it saves 2.5 % of loop-body walks on logic against the third that Done when asks, so the issue's premise does not hold as built
Changelog: none
Issue: wrong I7: the cost is not dominated by re-walking the tail before the first skip. Without the book, an ideal resume (195 of 247 rewalks resumed) cuts only 1075 of 43264 loop-body walks on packages/logic, so Done when's "drop by a third" cannot hold through this change
Comment: #4419 Traced the first differing question (cold, packages/logic, no book). In sv_lattice (sv_lattice.nika), the walk that stands resumes at `while i < n` (byte 10019, stmt 11; the trial's loop at stmt 4 is `for r in rows`, byte 9753), and the resumed question `i <= n` lacks the fact `cols.len()@9753 == 0`. The trial held that fact at the same loop head, and the full rewalk holds it too. bounding_mark/bounding_back restore facts.facts/ints, so the fact comes from state outside BoundsMark (the entry-value name of loop 9753, suspected to be rebuilt while walking stmts 5-10). The no-book run still has 2908 normalized questions in "on" that "off" lacks (mostly in sv_lattice and the sv_simplex hermite fields). Gain: -2.5 % loop.body; with HEAD's book +25 % (book misses).
Comment: #4419 Tree note: after restoring HEAD's bounds_walk.nika, both a warm and a cold `lower-std` (NIKAIA_NO_CACHE=1, fresh XDG_CACHE_HOME) leave crates/nikaia-compiler/src/nikaia.proofs at +15/-28 against dbd1bb9a7. This is HEAD code's own output, uncommitted, left in the tree.
Friction: the `NIKAIA_ASK_LOG` byte gate also matches other functions' bodies that span the same byte, so the logs interleave several functions; a function-name gate would have saved turns
Disk freed: /tmp/s4419c removed; target/nikaia-project-tests 2.2G, / 12G free (84 %), no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Needs: #4450
