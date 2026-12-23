Result: done
Files: crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/nikaia.proofs
Commit: project_drive_static_libc finds --target with a for over 1..<len, so its index arithmetic is proved and the unproved-overflow ratchet holds
Body: the while k + 1 < args.len() loop added one unproved overflow (1007 against the ledger's 1006); the for loop reads args[k - 1] and args[k], same result, proved.
Pushed: local 8cfd1a3bbeb57652299d4f08e690b3795df1ff3c
Tests: scripts/unproved.nika --check current (index 1004, overflow 1006, division 3)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: f7c79f8a62dbd818fe69f0af50ec7e5df50f6903bf09f6a0f78af6e708cef16e
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
