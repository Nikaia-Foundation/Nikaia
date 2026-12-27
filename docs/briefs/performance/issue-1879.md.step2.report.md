Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/README.md tests/compiler/tests/a_tree_freed_in_parked_segments_finds_its_own.nika tests/compiler/tests/a_tree_freed_in_parked_segments_finds_its_own.sharing tests/compiler/tests/a_tree_freed_in_parked_segments_finds_its_own.stdout 
Commit: A free beyond a block's current segment finds its segment by its address, not by a walk over the parked ones
Part: #1879
Changelog: none
Reviewed: 05733225ddd949750fe4e1b70aea346af0c7c7622c2aa7458704ae56b1289a28
Pushed: local 2cb82fc6508baec5e4c27ec40f4794fb898516cb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
