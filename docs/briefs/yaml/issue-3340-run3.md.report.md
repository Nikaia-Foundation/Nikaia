Result: done
Files: benches/yaml/load/load.nika benches/yaml/README.md
Commit: benches/yaml: load appends each node to its output as the Rust programs do; every input below saphyr's
Body: With #3705 and #3706 landed, load small was the one row still behind saphyr: 715,430 against 715,121 Ir (callgrind, no branch-sim, 90b55b9e). The program's main counted 382.8k against saphyr's 399.9k; the gap was the dynamic loader (76 imported symbols against 63; 696 relative relocations against 372). The bench's load.nika built an escaped String plus an f-string per scalar where load_saphyr.rs pushes onto `out` (events.nika already appends that way). It now appends the same way: load small 676,298, large 3,544.1 M to 3,088.8 M, suite 5.5 M to 5.0 M, output byte-identical. The bench at 90b55b9e (--tsv, branch-sim): events small 604,131 against saphyr-parser's 625,076, suite 4,849,785 against 5,309,258; load small 679,994 against 716,385, suite 4,989,564 against 5,916,161. Every input counts 0.56 to 0.97 times saphyr. README table, tokens and the "Where yaml is behind" text are updated.
Fixes: #3340
Pushed: local 9af094617a89f226adb1090256c2e8b0d412213c
Tests: benches/yaml/bench.nika run twice in full (before and after), plus --tsv for exact counts; each run checks every program's output byte for byte; scripts/pre-push.nika green
Gate: green
Deviation: The first To-build items (patches, measurement) landed in earlier runs (d5aede158, 72cc516f1); this run built only the last gap (load small) and the README.
Found: none
Needs: none
Changelog: benches/yaml: the load bench appends each node to its output as the Rust programs do; yaml events and load now count fewer instructions than saphyr on every input (small 0.97 and 0.95, suite 0.91 and 0.84)
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 5.9G, / 8.3G free; no cache entries created by this run)
Reviewed: ef8ca9c5fd288f89992813b0f471f2fc2d43b409c29d98204366897d18abffc6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
