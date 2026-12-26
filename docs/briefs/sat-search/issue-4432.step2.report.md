Result: partial
Files: tests/compiler/tests/solver_regress.stdout
Commit: solver_regress expects the case count of the new SAT propagation
Part: #4432
Body: The order of the watch lists changed in 42ac03fb11, and with it the search: ring_2exp4_5vars is proved in 19476 cases instead of 23879, its certificate checked as before. 42ac03fb11 went in with this test red; this commit repairs it.
Changelog: none
Tests: `nikaia test --project tests/compiler --filter solver_regress`: its two lines of the ring file were the only difference
Gate: green
Reviewed: 5f400c158035c84e0b386f98ddf457cd9e78329914763def593bd024e92722b1
Pushed: local bf7d7339d9e63df91a44859f0683e865e7998059
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
