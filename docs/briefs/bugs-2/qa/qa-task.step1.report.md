Result: done
Files: crates/nikaia/tests/it/typecheck.rs
Commit: tests: the refused match arm of a lent enum is asked of a trait method
Body: Since fb41ebd57 (#4500) a free function keeps such a view beside its own text, as it does a field read; a trait method's String result is still refused with NK1104.
Pushed: local 0c4f1a8a3bc66c8cdda3daf86cd67dad428f2f4b
Tests: it typecheck match-arm tests
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 2a5d69d8de255b982ced7c0436b548425ed70e9f334f8f7d0899af5450f25ff9
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
