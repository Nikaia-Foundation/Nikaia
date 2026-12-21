Result: done
Files: scripts/grammar_arrow.nika scripts/tokens.nika scripts/where.nika scripts/probe.nika tests/compiler/tests/where_outline.nika
Commit: grammar_arrow, tokens, where, probe: their paths pass the raw path sink check by proof (ADR-raw-sinks-1 D13, D14)
Part: #2473
Changelog: scripts/grammar_arrow.nika, tokens.nika, where.nika (--outline) and probe.nika (--file) refuse a path outside the working directory (exit 2); where.nika reads the files it walks under the directory walked
Reviewed: 1a7c421a5838a4dfd842f857936a226352c3b13fdcb57ddb36c950c1792fad67
Pushed: local 7e84001b0cb82518e5ffb2921246a46eee793381
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
