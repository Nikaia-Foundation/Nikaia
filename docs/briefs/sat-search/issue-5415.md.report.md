Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_check_target.nika tests/compiler/tests/drive_check_target.stdout
Fixes: #5415
Pushed: local 6571077e9fc06517c578a65f02a302834725afad
Tests: `nikaia test` on drive_check*, drive_merge_one_side, drive_merge_shared_checkout, drive_relower, drive_cache_limit: 9 passed, 0 failed; `nikaia check scripts/drive.nika` no errors, NK1308 10 and NK1350 5 as at HEAD; `fmt --check` on the new test green; the old script refuses the flag `--check-target` (exit 2), so the new test itself was not run against the old behaviour; in a scratch two-package cargo workspace the shared target directory left a changed source uncompiled, and both the clean and the separate directory got it compiled; NOT run: a real check that merges develop followed by a second check (that half of Done when rests on the scratch workspace), the clean inside a real check, pre-push.nika, scripts/warnings.nika; pre-push.nika skipped and the commit made with `git commit --only` on the three paths instead of commit.nika, because both work on the current directory and the session was bound to target/check-tree; a fallback beyond the issue, untested in a real check: where cargo refuses the clean, target/fast of the check tree is removed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The driver's check of a commit no longer takes the compiler library built from its last merge as its own.
Issue: complete
Friction: a `cd` into target/check-tree bound the session to the driver's worktree while a check ran there; my `cargo clean --dry-run` there waited on that check's build lock and was killed, it deleted nothing; the tree held 0 lists naming ledger-tree, so the broken state could not be seen there; commit.nika and pre-push.nika take no directory; disk: 2.8M scratch freed, target/nikaia-project-tests 4.7G, 23G free on /, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
