Result: blocked
Pushed: none
Tests: none (nothing built; blocked before the first edit)
Gate: green
Deviation: none
Found: #4335 builds on #4297's open work: its baseline "after 11be3458" is 11be34584 (The bounds walk and the solver read a term's variables by number, Part of #4297), which sits only on queue/performance (not on origin/develop, not on this lane's HEAD 10f73d7c2); it rewrites packages/logic/src/prover_arena.nika (drops var_names, adds variable_numbers/by_name/variable_node), logic_lia.nika, logic_normal.nika, the same code To build item 1 (var_ids goes) and item 2 change, so building on HEAD would conflict with it and could not be measured against the issue's 3.99 M baseline
Needs: #4297
Changelog: none
Issue: broke I3: the dependency on #4297 (its commit 11be34584 on queue/performance) is written as "Follow-up of" and "After 11be3458", not as "Needs #4297", and the commit is not on the solver lane, so the driver queued the issue before its base landed
Comment: #4335 Blocked until #4297's commit 11be34584 (on queue/performance) reaches develop and the solver lane: items 1-2 rewrite the prover_arena.nika / logic_lia.nika / logic_normal.nika code that commit changes, and the 3.2 M target is measured from its tree. Item 3 (bounds walk maps) is the prover lane's per the comment of 2026-12-20.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Needs: #4297, #4350
