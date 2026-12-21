Result: done
Files: scripts/cycle.nika tests/compiler/tests/release_released_list.nika
Commit: cycle.nika: its paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D14)
Body: DIR from cli::args is refused unless `path::is_below` (exit 2); owner.txt, released.txt, the lane listing and QUESTION open under `fs::Root::Dir(".")`; the literal toolchain lookup stays under Anywhere. release_released_list runs cycle.nika in its scratch directory with relative lane names and symlinked target/ and scripts/.
Part: #2472
Changelog: scripts/cycle.nika takes its DIR only as a relative path below the working directory and opens its files under `fs::Root::Dir(".")`.
Reviewed: 76a7259834af9cf3504e1e964b16f67ad5f53ca7f34e14f904daf10b9bcb7b8a
Pushed: local 04452a890e6e04b9933e41591dba45a6c4bc11d6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
