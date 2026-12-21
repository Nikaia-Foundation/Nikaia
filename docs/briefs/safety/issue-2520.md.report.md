Result: done
Files: tests/compiler/tests/a_library_raw_sink_builds_only_where_the_application_allows_it.nika tests/compiler/tests/a_library_raw_sink_builds_only_where_the_application_allows_it.stdout
Commit: A two-package test of NK1309: a library's raw-sink allowance builds only where the application allows it
Body: The test builds a library that reads a line from stdin and hands it to process::run (untrusted-program, ADR-raw-sinks-1 D10) with [allow] untrusted-program = true, and an application using it at [build] raw-sinks = "error". It shows: the library alone checks with exit 0; the application is refused with NK1309 at the library's line, the help naming `untrusted-program = true` under `[allow.packages.lib]`; it builds with that table, and with --allow=lib:untrusted-program; the library's own raw-sinks = "warn" changes nothing (still NK1309). No compiler change: the check of b1edb768b works as ADR-raw-sinks-1 D5 says. The application sets raw-sinks = "error" because the default in project_settings.nika and Part III today is "warn" (a warning instead of a refusal).
Fixes: #2520
Tests: nikaia test --both-settings --project tests/compiler --filter a_library_raw_sink_builds_only_where_the_application_allows_it passed; pre-push green; no fails-before run, since the test pins behaviour already built, no fix
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: rules-gap: the issue does not say that raw-sinks defaults to "warn" (Part III 13.3, project_settings.nika manifest("raw-sinks", "warn")), so an application with no [build] raw-sinks only warns with NK1309 and the issue's "refused" needs raw-sinks = "error" in the application; ADR-raw-sinks-1 D3 still says the default is error
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.3G, 13G free, no new entry over 100 MB)
Reviewed: 7aaef373a5f453d912606c52efe3ba8f0236722a217e84583ad3e2d3daf370c9
Pushed: local 2d882ff1bdadbe7a3ffb455ceaa56598dca534f5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
