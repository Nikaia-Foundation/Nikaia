Result: done
Files: scripts/pre-push.nika tests/compiler/tests/pre_push_generated.nika tests/compiler/tests/pre_push_generated.stdout tests/compiler/tests/pre_push_lowered.nika tests/compiler/tests/pre_push_lowered.stdout tests/compiler/tests/pre_push_derived.nika tests/compiler/tests/pre_push_derived.stdout
Commit: pre-push takes --only NAME,NAME, and pre_push_generated runs its five cases with --only lowered-digest,derived in one program again, 54 s for both settings instead of 157 s over three programs
Body: Measured in the test's temp repo, warm (2026-12-02, HEAD 5d52e0e92): a whole pre-push run 12.5 s, of it adr-refs 7.5 s (its own `nikaia run`), cargo fmt 1.6 s, checkout-index 0.6 s, badges and bump 0.2 s; lowered-digest and derived, the only lines the test reads, are hashing. `--only` runs only the named checks after `index`, nothing else prints or fails. pre_push_lowered and pre_push_derived (the two earlier splits) are merged back into pre_push_generated as the commit adding the digest check had it, same five cases and the same expected lines. Before, `nikaia test --both-settings --filter`: pre_push_generated 66.5 s + pre_push_lowered 33.2 s + pre_push_derived 56.8 s = 156.6 s; after, pre_push_generated 53.7 s. pre_push_staged_only still runs the whole script. No time limit touched.
Fixes: #2901
Tests: nikaia test --both-settings --project tests/compiler --filter pre_push_ (pre_push_generated, pre_push_staged_only) ok on $NIKAIA_OLD; pre-push green; no fails-before run, since this changes test cost and adds no fix
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: pre-push: `--only NAME,NAME` runs only the named checks; pre_push_generated is one program again and about three times cheaper
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.4G, / 8.2G free, no new cache entry over 100 MB)
Reviewed: 935d4447cb047f7092d882442ab17d06bdd3681b7a07403f6ef67c3261119bda
Pushed: local d6f6323ff2896a462a6e3c672f54db7bc89423a9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
