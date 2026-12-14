Result: partial: the 12 single-file hooks read stdin. Left: the directory and two-file hooks, and step 1 of #2470 (drive_read under Dir("."))
Files: scripts/drive.nika tests/compiler/tests/drive_changed.nika tests/compiler/tests/drive_docs.nika tests/compiler/tests/drive_scripts_only.nika tests/compiler/tests/drive_named_filters.nika tests/compiler/tests/drive_post_body.nika tests/compiler/tests/drive_close_fixed.nika tests/compiler/tests/drive_queue_fixed.nika tests/compiler/tests/drive_queue_add.nika tests/compiler/tests/drive_local_tests.nika tests/compiler/tests/drive_wip.nika tests/compiler/tests/drive_improve_plan.nika
Commit: drive.nika: test hooks that take a file read it on standard input
Body: Supervisor decision on #2577. drive_stdin (io::read_to_string) now feeds these hooks: --changed, --docs-only, --scripts-only, --named-filters, --local-tests, --post-body NAME, --queue-add, --fixed-in, --closes-in, --found-issues, --improve-issue, --comment-issue. Each drops its FILE argument and opens no file a caller names; the tests pass the text with process::Input::Text and their .stdout files are unchanged. NK1308 in check scripts/drive.nika went from 352 to 328 (main's lines 5500 and up: 55 to 45)
Part: #2577
Tests: nikaia test --both-settings --filter drive in tests/compiler: 29 passed, 0 failed; nikaia check scripts/drive.nika exit 0; pre-push green
Gate: green
Deviation: drive_read still opens under Anywhere, and the hooks that take a directory or two files are not converted, because stdin carries one text and no directory: --report-aside DIR, --queue-plan/--queue-check LIST (DIR via dirname), --improve-plan REPORT EXISTING, --rewrite R LOG, --time-up DIR, --run-record DIR, main DIR --lines, --improve-issue's BATCHDIR, plus the cases of drive_cleanup, drive_proved, drive_run_body, drive_wake and drive_relower
Found: NK1106's help names a form it then refuses (traced to NK1106's help text for a literal-bound name; the check is which origin the type checker gives an annotated literal binding). Probe at 7e7f06738: `use std::process` / `fn main() throws { let text = "a\n"; let out = process::run("cat", []; stdin: process::Input::Text(text)); print(out.stdout) }` gives NK1106 with help `declare let text: String = "a\n"`; with `let text: String = "a\n"` it gives NK1106 again ("a view of a String", help `.clone()`). Expected: the declared form compiles, as the first help promises, or the help does not offer it
Needs: none: the supervisor decided the directory and two-file hooks on 2026-11-21 (lanes under target/drive-test/, read through Dir("."))
Changelog: Driver test hooks that take a file now read its contents on standard input, and open no file named on the command line (ADR-raw-sinks-1 D11)
Issue: broke I2: To build orders every --hook FILE a test calls onto stdin, and Done when asks for helpers under Dir("."), but the decision covers only one text per hook, so the directory hooks have no route
Comment: #2470 step 1 (drive_read and the leaf helpers under Dir(".")) waits for the #2577 decision on directory and two-file hooks; the single-file hooks read stdin as of this commit
Friction: none
Disk freed: none (cache 1.3G, / 11G free, no new cache entry over 100 MB)
Reviewed: 50c19bb154a80eb8727a3e6a2d7ea777463665241a9b8fadd2caa38773f6601c
Pushed: local ef5e2851e42259fbe9458f65fe56e9712cb96648
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
