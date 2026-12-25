Result: done
Files: scripts/perfgate.nika tests/compiler/tests/perfgate_baseline.nika
Commit: perfgate: sum one totals line per callgrind file, not summary and totals both
Body: callgrind ends each output file with a `summary:` and a `totals:` line holding the same figure; `summed()` grepped both, so every callgrind count was twice the real one. It now reads each `{out}.<pid>.callgrind` through `fs::read_dir`/`fs::read_to_string` and adds its `totals:` (else `summary:`) once; `files` counts files. The test's stand-in valgrind now writes both lines like callgrind; it fails on the unfixed script.
Part: #2904
Reviewed: 00e57ce9e7c414edbac6d9e874be26f3974807bc65c0f04ab90f8c8810990382
Pushed: local f17fee56f9523f38e1b4ee4d4d3d13cfe7d8117a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
