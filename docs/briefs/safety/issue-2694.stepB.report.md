Result: done
Files: scripts/agent.nika scripts/analysis_cost.nika scripts/batch.nika scripts/check-spec-blocks.nika scripts/commit.nika scripts/cycle.nika scripts/drive.nika scripts/fixed-issues.nika scripts/gate.nika scripts/java_binding.nika scripts/ledgers.nika scripts/native_build.nika scripts/pre-push.nika scripts/release.nika scripts/slot.nika scripts/status.nika scripts/tokenspeed.nika 
Commit: Our scripts prove what they hand process::run as an argument (ADR-raw-sinks-1 D18)
Body: Each argument read from outside is guarded with process::is_operand, written behind a literal (--message=, --profile=, ./), or joined under a root of the canonical working directory or user cache; agent.nika takes an absolute brief below the working directory; drive.nika only partly (98 sites left).
Part: #2694
Tests: nikaia check of each script (0 errors), pre-push green, slot.nika runs for a BASE below the cwd and the cache and refuses /etc/x, agent.nika takes a relative and an absolute brief and refuses -x and /etc/passwd
Reviewed: 7b8cd526907d6d6974fd072e4e12f2f0298e9637a3370b7d9d278e64f8ff07ca
Pushed: local e63470270b2a89cb7d368b57871fdd81bdaedc01
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
