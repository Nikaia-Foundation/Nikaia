Result: done
Files: tests/compiler/nikaia.lock
Commit: tests/compiler: the lock file pins winnow-grammar fd0ec50 again after the merge with develop
Body: Merge d4675e62f6 took develop's side of tests/compiler/nikaia.lock and dropped the pin move of c3da9256d1, while Cargo.toml kept fd0ec50, so ledgers --check could not build it --locked.
Pushed: local 8db07c2e50e00aeb92f492500cec11400849a8df
Tests: build --locked of a clean copy of tests/compiler passes and all four ledger files match; with the unfixed lock it fails with the same --locked error; pre-push green (badges stale, the driver's)
Gate: green
Deviation: ledgers --check was not rerun whole (about 10 min); only its one stale directory, tests/compiler, was built
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: a driver merge resolved a lock conflict by taking develop's side, which silently dropped the lane's pin move
Disk freed: 8.6G cache, 20G free
Reviewed: f36150ed6f5f29cb55ed1b2fa0c12200d6d1975253cafb04ce14a8ad299d9335
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
