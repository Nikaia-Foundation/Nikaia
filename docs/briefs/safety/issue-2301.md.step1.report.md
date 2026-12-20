Result: done
Files: scripts/scratch-root.nika tests/compiler/tests/the_scratch_root_tool_rewrites_a_temporary_directory.nika tests/compiler/tests/the_scratch_root_tool_rewrites_a_temporary_directory.stdout
Commit: scratch-root.nika moves a test from mktemp and Root::Anywhere to fs::scratch()
Body: The migration tool of #2301: a mktemp -d becomes fs::scratch(), a path under it opened under Anywhere is opened under the root, a joined path is join, the directory as text is path().to_text(), its rm -rf goes; a root() or toolchain() helper reading /proc becomes env::current_main()/current_exe(); every other site prints FILE:LINE: left.
Part: #2301
Reviewed: ac1fba10328215e8b8a11906b22fc832205ed535f404903f694589064cf0fb05
Pushed: local 174d46514fd08d7d812ecd1c31f9a9879caf91b5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
