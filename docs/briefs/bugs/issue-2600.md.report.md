Result: done
Files: tests/compiler/tests/grammar_entry_nested_type_arg.nika tests/compiler/tests/grammar_entry_nested_type_arg.stdout tests/compiler/tests/grammar_entry_nested_type_arg.stderr
Commit: A grammar entry call takes a nested type argument: a test pins M::read[collections::HashMap[String, String]]
Body: The issue's probe already parses on HEAD fc47029d3 (target/fast/nikaia built from it): it draws NK1250 (no arm takes `Map`), and with the `Map(K, V)` arm built under #2599 it runs; no compiler change needed, the commit adds the test the issue asks for (reads a two-entry document into a HashMap through the nested-type entry call, prints 2 and 2, empty .stderr pins no warning).
Fixes: #2600
Tests: nikaia test --project tests/compiler --filter grammar_entry_nested_type_arg passes; no fails-before run possible, the parse defect is already gone on HEAD and on $NIKAIA_OLD (same commit); probe p2 (the issue's, unchanged) gives NK1250 not a parse error; Vec[String] and bare collections::HashMap variants also reach NK1250
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the probe's parse error no longer reproduces on develop fc47029d3 (it parses and reaches NK1250); the fixing commit was not identified, likely the module-qualified map type work under #2599
Friction: none
Disk freed: none (cache 1.8G, disk 14G free, no new entry over 100 MB)
Reviewed: a435adb91f80925f0d26ebb5c0dc2f9ee710faf34c5a77892ef7067ded92addd
Pushed: local 428ba78abc1698d83e8381138a8bf7524a90553a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
