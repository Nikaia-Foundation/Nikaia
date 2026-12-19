Result: done
Files: tests/compiler/tests/list_element_clone_cut_pushed.nika tests/compiler/tests/list_element_clone_cut_pushed.stdout
Commit: tests: a clone of a local list's text element, overwritten after, gives a cut pushed into a local list (pins #2436)
Body: the issue's probe prints `a` on develop (769f69dfb, $NIKAIA_OLD); it was fixed by "A clone of a list's text element is a buffer of the frame's own" (f34560710, Fixes #2014, 2026-11-21: buffers.nika made_here makes a clone of `xs[k]` of a Vec[String] local a frame buffer), which landed after #2301's run (342a1fd17, 2026-11-20) that filed the Found; the new test pins the issue's shape (local list, element overwritten after the clone, cut pushed into a local list) in main and in a function taking the list by value
Fixes: #2436
Pushed: local 061951db9057bc0767c8da5fb2561e233de63d91
Tests: list_element_clone_cut_pushed green --both-settings on $NIKAIA_OLD (HEAD 769f69dfb); fails-before not run: no binary older than f34560710 exists in target/bins and a second target/ is not allowed; pre-push green (page-examples skipped)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.9G, / 11G free, no new entry over 100 MB)
Reviewed: 853e932ae0acd7f1aede0bf7e0c17e5513a5b3fc19b1e3fa38201fd961545a1e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
