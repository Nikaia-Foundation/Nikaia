Result: done
Files: benches/perf.baseline
Commit: perf.baseline: record check.drive's output after the warnings sweep of drive.nika
Body: The unproved ratchet grew by two index sites (56ed4af98's grammar_packages.nika, 0343c0bb4's check_function.nika), now guarded. The next short check, perfgate --digests, was red too: 3bf191f08 turned one .collect().len() in scripts/drive.nika into .count(). Only the digest field changed; no count was raised.
Pushed: local 8c7b5ba215c7db4c9b024e3d925910a3573ccc1e
Tests: unproved.nika --check current (compiler index 1004); tests/compiler filters grammar_typed, clone, lowered_digest 51 passed; pre-push green; perfgate --digests green
Gate: green
Deviation: perf count rows (brc, check.gate, check.chain) left to the driver
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: origin/develop (896775832) also rewrote the check.drive row for its own drive.nika, so merging this batch will conflict on that line and needs the digest recorded again from the merged file
Disk freed: none
Reviewed: 41b3559dbd509f8ba05edceb88bf7f1363bf62ab0dbcd129fa0f95ae5e2ff63f
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
