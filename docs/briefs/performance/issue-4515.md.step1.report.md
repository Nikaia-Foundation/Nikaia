Result: partial
Files: crates/unsafe/task-block/src/classes.rs
Commit: task-block maps its pages through glibc's mmap64, the name std already imports: one symbol fewer for the loader, json-small's loader 151,088 to 149,663 instructions
Part: #4515
Changelog: none
Reviewed: 15fc5b23a462323cd1c0c3ed49c923ad072fda0518665954ad6f336f57eb19a2
Pushed: local 4c719ae645e3be82b63cbd94908eeeee3cee03c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
