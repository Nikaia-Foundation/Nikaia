Result: done
Files: tests/compiler/tests/text_push_is_inlined_into_the_json_package.nika tests/compiler/tests/text_push_is_inlined_into_the_json_package.stdout
Commit: The json package's character pushes stay inlined: a test pins that no out-of-line Text::push is left in a json program
Body: Already fixed on develop by "A block's Text::push of an ASCII character with room left is inlined at the call site; a wide character or growth goes out of line" (the fix for #1864, 2026-11-16 12:35) and "Text::push is inline(always), so no target leaves an out-of-line copy (arm64 kept one)"; the Found came from the json bench commit of 11:29 the same day, before them. Probe: benches/game/json/tree.nika built as game.nika builds it (opt-level 3, codegen-units 1, overflow-checks off, --cpu=x86-64, json path dependency) with HEAD's target/fast/nikaia: `nm -C game | grep 'text::Text>::push'` lists only `push_slow`; with a sysroot copy whose Text::push is the old `#[inline]` push_or_end body it lists `t <task_block::text::Text>::push` (out of line). Cause as suspected: Text::push (crates/unsafe/task-block/src/text.rs) inlined push_or_end's growth and encode_utf8 and became too big to inline; the fix moved those to a cold push_slow. The new test builds a json-package consumer at the game's settings, prints the round-tripped text and counts out-of-line Text::push symbols (0).
Fixes: #2073
Tests: new tests/compiler/tests/text_push_is_inlined_into_the_json_package green at --both-settings with text_push_is_inlined_into_a_loop; failed with the old push (NIKAIA_SYSROOT copy with the pre-fix push body: "out-of-line Text::push: 1"); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: the Found gave no probe a run could repeat (no command, settings or input for json-large, only figures) and no expected output; broke I7: cause unknown though the same-day fix for #1864 had traced it
Owner: none
Comment: none
Friction: none
Disk freed: scratch probe builds (json program x3, HEAD copy); cache 2.1G, disk 8.7G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 42957cd04baf2c908f8fb99f00c89affcef378bfa4bea0aabfaadfe38428091e
Pushed: local 783333974f8f6618132526bcec9722bca7fcd5b0
