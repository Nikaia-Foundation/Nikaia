Result: done
Files: docs/builder-facts-lookup.md
Commit: builder facts: a stdin-reading program under callgrind needs io-method blocking
Body: The one Friction point is a rules gap: the io-blocking rule stood only in docs/measuring.md, which a builder does not get, and the injected Measuring section of the lookup lacked it. That section now carries it with the by-hand command (NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml, the file game.nika's nikaia_env writes, timeout -s KILL), and its Paths gain `bench` and `valgrind`, so a game-bench brief gets it in its prompt. Runtime detection of valgrind would be new Rust in the std runtime (CLAUDE.md), not taken.
Fixes: #2361
Tests: docs only; scripts/pre-push.nika on the staged file
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / 9.2G free of 252G, no new cache entry
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: b075b61032363bc78c8256ce44322f3d1a29c43b7d771617011eddc4fcfa70e8
Pushed: local db8dcfd3fdb01a056731e29ff0ef7f4ace3d47e0
