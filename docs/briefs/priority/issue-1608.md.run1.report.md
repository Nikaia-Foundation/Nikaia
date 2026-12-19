Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none (nothing built; checked before the first edit)
Gate: green
Deviation: none
Found: the code reserved for #1608, NK1394, is taken: bebe05e18 (2026-12-15, "Warn with NK1394 where a value made for a call is lent to a parameter the callee copies whole", #3823) uses it in crates/nikaia-compiler/src/check_takes.nika:2779-2792, check_core_call.nika:1158, ty.nika:2008 and keeps.nika:3875, so step 1's warning (and step 5's error) has no free code
Needs: supervisor decision: reserve a new free NK1xxx code for the text `.len()` warning of #1608 and write it into To build item 1
Changelog: none
Issue: broke I3: the reserved code NK1394 was taken by #3823 two days after the reservation, the second such collision for this issue (NK1389 before it)
Owner: none
Comment: #1608 Run stopped before the first edit: NK1394, reserved for this issue on 2026-12-13, was taken by bebe05e18 (#3823, "Warn with NK1394 where a value made for a call is lent ...") on 2026-12-15. Needs a new reserved code; the build can start as soon as To build item 1 names it.
Comment: #3823 This issue's warning took NK1394 (bebe05e18), which the supervisor had reserved for #1608 on 2026-12-13; #1608 now needs another code.
Friction: a reserved NK code is not recorded anywhere a builder of another issue sees it, so it was taken again (NK1389 by 7537f8553, NK1394 by bebe05e18)
Disk freed: none (nothing built)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
Needs: #4063
