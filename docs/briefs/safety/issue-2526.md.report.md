Result: done
Files: website/safe/index.html tests/page-examples/EXPECTED.txt
Commit: The safety page names the raw-sink rule, marked specified, not built yet (ADR-raw-sinks-1)
Body: a tile "Raw markup, SQL, paths and programs" in Layer 2 of website/safe/index.html (D1-D4: escaping by default, a raw sink needs a proof or an [allow] key, else NK1308; today a warning by default), chip Specified, not built yet, links to ADR-raw-sinks-1 and #1253; example a process::run whose program comes from another program's output plus the [allow] untrusted-program line; EXPECTED.txt re-recorded (the new block is index.html #6, the later two shift by one)
Fixes: #2526
Pushed: local 0b0bc4f298419c6c4f27d52b6a74b2593bfe451b
Tests: tests/page-examples `nikaia run` diff shows only the new block and the shift; pre-push green with both files staged (index, fmt, adr-refs, badges, version, page-examples)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Website: the safety page names the raw-sink rule (ADR-raw-sinks-1), marked specified, not built yet.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (project-tests cache 1.3G, disk 13G free, no new entry over 100 MB)
Reviewed: 57185a83496553d1e7fdace8f7287349ed9567f2a123b31f84be6dc4d8afff3c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
