Result: partial
Files: tests/compiler/tests/known/a_message_reads_another_packages_message.nika tests/compiler/tests/known/a_message_reads_another_packages_message.stdout tests/compiler/tests/known/a_message_that_pauses_is_refused.nika tests/compiler/tests/known/a_message_that_pauses_is_refused.stderr tests/compiler/tests/known/a_trait_that_says_sync_promises_it_to_other_packages.nika tests/compiler/tests/known/a_trait_that_says_sync_promises_it_to_other_packages.stdout
Commit: Known defects: another package's error message in a message, and a message that pauses
Body: Three programs that fail today: an error's `message` that calls another package's `message` is NK1343, one that pauses is NK1343 instead of NK1129, and a method of a `sync` trait does not promise it to another package.
Part: #5045
Pushed: local 568a5007e79acd301e254ff84dff735981d6776b
Tests: all three fail on HEAD
Gate: green
Changelog: none
Reviewed: a22c6990156385bad1d4fe5841d95dd815c449aca168c197d73803cfac53e9d5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
