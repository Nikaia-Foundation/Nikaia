Result: done
Files: scripts/unproved.nika
Commit: unproved: a check that fails without a refusal prints its exit code and peak memory
Body: The mark check of ff306086 failed with "nikaia check failed:" and nothing after it. On HEAD the same package is current (index 870, overflow 909, division 3, pub-field 0). The line now says how the child ended (-1 is a signal).
Pushed: local 75215b6cc829f31ba0ca023a905a58cb90de8deb
Tests: unproved.nika --check --package crates/nikaia-compiler/src green on HEAD (79 s); unproved_ratchet_fails_when_a_count_grows ok; std and runtime were current in the red log
Gate: green
Deviation: the red did not reproduce, so no cause is fixed; no new test, only the text of a failure line changed
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the red step's child exited non-zero with empty stderr while logic-sound, clippy, perfgate and ledgers ran beside it (check alone: 122 s, 2.9 GB peak, 15 GB machine, no swap); cause unconfirmed, a kill under load is a hypothesis, kernel log lost at the container restart
Disk freed: none (test cache 3.3G, 23G free)
Reviewed: 1553075635b5033872d53f117e7d140edc523576ab11256af13915ac0b81eaef
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
