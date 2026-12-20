Result: done
Files: scripts/batch.nika tests/compiler/tests/batch_auto_accept.nika tests/compiler/tests/batch_frontmatter.nika tests/compiler/tests/batch_lines.nika tests/compiler/tests/batch_supervisor.nika tests/compiler/tests/found_collected.nika
Commit: batch.nika: its paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D14)
Body: DIR from cli::args is refused unless `path::is_below` (exit 2); the briefs, reports, batch.txt, review.txt and tokens.txt under it open under `fs::Root::Dir(".")`; the literal toolchain and template reads stay under Anywhere (a symlinked target/ leaves Dir(".") at run time). The batch tests run batch.nika in their scratch directory with DIR `.` and symlinked target/ and scripts/.
Part: #2472
Changelog: scripts/batch.nika takes its DIR only as a relative path below the working directory and opens its files under `fs::Root::Dir(".")`.
Reviewed: fc6d21a8e784545ac048b082301e7b5b152a626f60877bc3d1a09007bb92d320
Pushed: local 29ea9027c9b388171108d58c1cca239cef1dc20c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
