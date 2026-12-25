Result: done
Files: crates/nikaia/tests/it/project.rs
Commit: it: an std entry evicted whole from the shared cache is not a write
Body: Two red steps, two causes. Unproved ratchet: `walked[at]` (21e1762301) and `pieces[at]`/`kept[at]` (c05aa7765b) were new unproved indexes; both are guarded in the commit before this one. project::a_second_project: the 2 GiB cache limit of the driver's environment let other tests prune the first build's std entry; the same text as d41903ee01 on queue/bugs-3, so the two merge cleanly.
Pushed: local 193e2c3540f15bd7dcd20e5af7d998f720a57030
Tests: it project::a_second_project (1 ok); tests/compiler --filter comptime --filter copy (120 ok); unproved --check green (compiler 972, ledger 973, not refreshed); clippy clean; pre-push green
Gate: green
Deviation: took another lane's unlanded test fix (d41903ee01) although its cause is not this batch's; scripts/drive.nika's 2 GiB default is unchanged (c94c879f62 on queue/http raises it to 4 GiB)
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the std-cache failure was already fixed twice on unlanded queue branches (d41903ee01, c94c879f62), so another lane meets it until one lands
Disk freed: none
Reviewed: 1b5c57385d9c631bc7e14e3b57f2b46f9bde06c0a2551d3da040513250154c83
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
