Result: done
Files: benches/overlap/lowered.nika benches/overlap/lowered.sh benches/overlap/README.md benches/overlap/pair.nika benches/overlap/sequential.nika
Commit: benches/overlap: the lowering bench is lowered.nika, run with nikaia run; lowered.sh deleted
Body: lowered.nika ports lowered.sh line for line (two projects at user-parallelism = "no", the task::overlap2 grep as the assertion, outputs compared byte for byte, callgrind instructions and mispredicts per pair for io-method auto and blocking, same table); it builds in target/overlap-bench instead of taking a directory argument, so no path comes from args; README's method and commands updated, pair/sequential comments name lowered.nika (nikaia fmt reindented them with tabs); NK1308/NK1318 warnings on paths and the program from process::run are the same class benches/yaml/bench.nika draws (7 there)
Fixes: #868
Tests: NIKAIA=target/fast/nikaia nikaia run benches/overlap/lowered.nika -- 2000: pair overlap2 yes, sequential no, outputs equal; auto 4072.5 | 13.05 | 7997.5 | 60.13, blocking 4071.6 | 13.03 | 11236.3 | 85.16 instr|mispred per pair; pre-push green
Gate: green
Deviation: lowered.nika takes no output-directory argument (lowered.sh's first): it always builds in target/overlap-bench, so no file path comes from args
Found: none
Needs: none
Changelog: none
Issue: broke I7: the Facts still describe the dead `ordering` key and task::read_pair, which 356a2e3 had already replaced (the comment of 2026-10-26 says so, the body was not rewritten)
Friction: none
Disk freed: none
Reviewed: 02c6c1198476d71db35e9dac8aca1d9c019eb2204b8616f9c684d2400071d8b1
Pushed: local 5752e1554863b5993ff41243d9e57280b00f7a7d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-20: auto-accepted (Result/Deviation as written)
