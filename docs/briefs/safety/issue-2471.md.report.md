Result: done
Files: scripts/agent.nika tests/compiler/tests/agent_script.nika tests/compiler/tests/agent_effort.nika
Commit: agent.nika: its paths pass the raw path sink check by proof
Body: Files beside the brief (record, run.json, report, debrief, DIR/ESCALATE, cost.txt, RED) open under `here = fs::Root::Dir(".")` (ADR-raw-sinks-1 D11); `--dir` from cli::args is refused unless `path::is_below` (exit 2); agent_transcript is now Nikaia, no `sh -c echo`: `$CLAUDE_CONFIG_DIR` (else `$HOME/.claude`, ADR-397 D1) + `/projects/` + the canonical working directory with non-alphanumerics as `-`, joined with a `path::is_component`-guarded session id (D14), under Anywhere; the uuid, the toolchain and docs/tokenspeed.md stay literal reads. The agent_script and agent_effort tests run agent.nika in their scratch directory (relative `--dir`, symlinked target/ and scripts/), since briefs must lie below the working directory. Needs the checker fix 1e7063c5.
Fixes: #2471
Tests: nikaia check scripts/agent.nika: only the 3 `--claude` program sinks (now lines 584, 594, 631), no trusted:, no [allow]; tests/compiler --both-settings --filter agent_ 5/5 green; --dir /tmp/x and ../x refused with exit 2
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: scripts/agent.nika passes the raw path sink check by proof: its files open under `fs::Root::Dir(".")`, `--dir` must be a relative path below the working directory, and the transcript path is built in Nikaia from the environment.
Issue: wrong I7 (built): the issue assumed no D11-D14 form covers the transcript under ~/.claude, but ADR-397 D1 (env is the operator's) plus a D14 guard does once a checker defect was fixed (1e7063c5: a clean local leading a guarded join a function hands back drew NK1308)
Owner: none
Comment: none
Friction: `nikaia fmt` on scripts/agent.nika rewrites the whole file (tabs, line splits) though pre-push only checks cargo fmt, so HEAD's script is not nikaia-fmt clean; I had to redo my edits from HEAD
Disk freed: 0 (target/nikaia-project-tests 1.3G, / 18G free, no new cache entry over 100 MB)
Reviewed: 16f2e751b9963c832e3d307b222c7b3ed1bff83860b090c358c65a7206e9ef7e
Pushed: local 95045c69a69272d38e6136538faeda3e50a319d6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
