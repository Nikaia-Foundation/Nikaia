Result: done
Files: tests/compiler/tests/a_handler_reads_the_message_of_its_parameters_failure.nika tests/compiler/tests/a_handler_reads_the_message_of_its_parameters_failure.stdout
Commit: tests: a handler reads the message of its parameter of code's failure and passes it on
Body: The issue's probe passes on develop, so this adds only the test that pins it. A compiler of 2026-12-22 07:27, kept under target/, still refuses the probe with NK1343, at its `throw error`: `run`'s channel is a sum (`Boom`, `io::IoError`) and no sum took the box. "emit: a handler passes a function value's failure on into a sum" (c7c1d4344d, for #3836) mends that; "emit: a method's failure is caught and handed on in its own channel" (66408714b0, for #3835) mends `error.message()` in the `catch` over a method that runs code. Both are named from their diffs and the refusals they answer, not from a build on either side of each. The wording the issue quotes (`Thrown<E>`) did not appear on that compiler either, so what changed that message is older and not identified.
Fixes: #3845
Tests: a_handler_reads_the_message_of_its_parameters_failure --both-settings ok; the same program on the 2026-12-22 07:27 compiler with that day's crates/ as sysroot: NK1343 four times (two `throw error` into a sum, two `error.message()` over a method's call). Probes ok on HEAD: function, method, pausing and sync, with a value, in a loop, two error types, arms by type, `error.full()`, a block guarded by `catch`, a function field, a kept `fn() throws`, a named function handed over, a caller's handler around it. pre-push green. No compiler source changed, so no build, lower-std or clippy.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected cause (`caught_boxed` not set for a callback's failure) does not hold on the 2026-12-22 compiler, where a handler that only reads `error.message()` runs; what failed there was `throw error` into a sum
Friction: none
Disk freed: none; target/nikaia-project-tests 2.3G, 26G free; entries over 100 MB: none
Reviewed: 414432bed983cf507233054d7c9f5ff1b1a21d05ff6db37b769c5dc3684566b2
Pushed: local 5f834fba5a48e3b1fec3af7bb0a21abd5ec5380a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
