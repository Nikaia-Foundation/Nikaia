Result: done
Files: crates/nikaia-std/src/compiler/project_drive.nika crates/nikaia-std/src/compiler/lowered/project_drive.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/src/project.rs crates/nikaia/src/main.rs crates/nikaia/src/run_fast.rs crates/orchestrator/src/cache.rs tests/compiler/tests/run_again_says_its_warning_once_and_reads_nothing.nika tests/compiler/tests/run_again_says_its_warning_once_and_reads_nothing.stdout
Commit: nikaia run: an unchanged file runs again from the record of its last run, not read or checked again
Fixes: #2421
Changelog: nikaia run of an unchanged file outside a project starts its built program at once from a run record (key, binary, every input's digest, the warnings said), replaying its warnings once
Reviewed: 16b162ed8173b54d653e73178fbd80dd33897d4a59939609cd8ef5bad26670cd
Pushed: local 4f2c15cf46a8b017a4d1a4bd1de50be658d75f93
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
