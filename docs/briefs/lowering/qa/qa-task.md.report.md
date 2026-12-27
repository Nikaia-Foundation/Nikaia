Result: done
Files: scripts/drive.nika
Commit: drive: a beside step's command is lent to its start, not cloned
Body: fixes the lane's NK1350 above the census (762933d03b). The other red, prove_kept.nika:301, is develop's own (99c10b33b3) and already fixed there by 7539dea30f: the lane gets it by merging develop, nothing changed here.
Pushed: local 3b388ce60177bbcc65076f87293eddfd6741923e
Tests: warnings.nika on drive.nika + prove_kept.nika with develop's hunk green (505/310, none above); drive.nika alone green; nikaia test --filter drive 57 passed; clippy 0; pre-push green with drive.nika staged
Gate: green
Deviation: prove_kept.nika not edited in the lane: carrying develop's hunk turned lowered_digest_names_its_set and walk-version red; a re-check of this HEAD without origin/develop merged would still name it
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: warnings.nika over a compiler .nika takes about 12 min (lower-std --findings), and a call that died with exit 144 left two warnings runs orphaned, still computing beside the next one
Disk freed: none (project-tests cache 4.9G, 7.9G free)
Reviewed: 5e53f2b6c58bcf0205161f1ea15986974bf20b264d377d2445b602188f661d0c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
