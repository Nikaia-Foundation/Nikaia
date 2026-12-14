Result: partial
Files: none
Commit: none
Body: nothing committed. At HEAD d9bc92d3c the committed LOWERED_DIGEST (e35dca34...) equals the digest of the committed set (recomputed from a git archive of HEAD), so lowered_digest_names_its_set passes there. The red run saw the driver's open merge: .git/MERGE_HEAD exists, lowered.rs and lowered/logic/lowered.rs are UU, the named digest 04e9eee4... differs from the working tree's set (48bc698b...).
Fixes: none-needed
Pushed: no
Tests: not run on the working tree (merge open, UU files are the driver's)
Gate: green
Deviation: did not touch the UU files (shared-checkout rule)
Found: none
Needs: the driver ends its merge; its next round rewrites the digest line (drive.nika, lowered.rs conflict note), or run lower-std once after the merge and re-run the test
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: QA was started while the driver's merge was still open, so the red state was not a commit's
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
