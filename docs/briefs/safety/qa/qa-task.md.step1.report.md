Result: partial
Files: packages/logic/rod/src/main.nika
Commit: The rod driver walks its file arguments with skip, not an index the prover cannot bound
Body: after #2371 the rod's args is outside, and `for i in from + 1..<args.len()` with from an if-value drew NK1302 on args[i], so every solver.nika run failed to build; args.iter().skip(from + 1) reads the same files
Tests: solver filter runs after both steps 7/7
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: c12f4d0ed09c32878763f8d9a42a8e2dac6e56c20f2d46375e7fb88b1daff995
Pushed: local 9ae17d79fe2f5aa3b378f97fa2d3e794b9db96ab
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
