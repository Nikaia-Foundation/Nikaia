Result: done
Body: nothing to build: every item of #1170 is on develop already; b3572097d "std: Bytes.text_lossy()" (lossy decode, U+FFFD), 82f5e63ca "print and println of Bytes write them unchanged" (raw bytes to stdout), 47eeed2c6 "project: ... the failures' report move into project_tests.nika" (project_tests_report_failures); project.rs run_tests only calls it
Pushed: none
Tests: bytes_text_lossy_replaces_what_is_not_utf8 and print_bytes_writes_them_unchanged pass on $NIKAIA_OLD (dbdd83689), 2 passed; the first's .stdout shows U+FFFD, the second's .stdout holds bytes 0xc8 and 0xff
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: the issue was stale: all of To build had landed under #1182 and #1859 (b3572097d, 82f5e63ca, 47eeed2c6) without Fixes #1170, so it stayed open and ready
Comment: #1170 Done on develop, no further commit needed: lossy decode is Bytes.text_lossy() (b3572097d, test bytes_text_lossy_replaces_what_is_not_utf8 shows U+FFFD); raw bytes to stdout is print/println of Bytes (82f5e63ca, test print_bytes_writes_them_unchanged); the failures report is project_tests_report_failures in project_tests.nika (47eeed2c6). Please close.
Friction: none
Disk freed: none; target/nikaia-project-tests 555M, / 48G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7

Supervisor: 2026-12-15: accepted, nothing to build; I closed #1170 as done on develop and set mandelbrot (#1616), which waited on it, to `ready`.
