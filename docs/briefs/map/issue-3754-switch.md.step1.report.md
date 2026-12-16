Result: done
Files: crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_proved_cut_copy_into_a_mut_raw_cut_is_lent_on.nika tests/compiler/tests/a_proved_cut_copy_into_a_mut_raw_cut_is_lent_on.stdout tests/compiler/tests/a_proved_cut_copy_into_a_mut_raw_cut_is_lent_on.stderr
Commit: A proved copy into a mut cut is lent on, not borrowed again
Part: #3754
Changelog: A copy into a `mut` cut of a list or a `raw` run whose range is proved no longer fails to compile (rustc E0596 on `&mut to`)
Reviewed: 7ac6d51aeb5e89ca9b32cf24919ef4cfaa815db55f55904c3832bb2a5122bddb
Pushed: local dd57b861a232e2f0662ff49543709295f6c1971d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
