Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/either_text.rs tests/compiler/tests/known/a_choice_of_made_text_and_a_lent_view_is_handed_back_from_the_keep.nika tests/compiler/tests/known/a_choice_of_made_text_and_a_lent_view_is_handed_back_from_the_keep.stdout tests/compiler/tests/a_choice_of_made_text_and_a_lent_view_is_handed_back_from_the_keep.nika tests/compiler/tests/a_choice_of_made_text_and_a_lent_view_is_handed_back_from_the_keep.stdout
Commit: A choice of text made here and a lent view, handed back as a view, keeps only the made text
Body: buffers.nika tails_made_here now lets a tail that names lent text (a String parameter, or a local view of no buffer of this frame: a_lent_text) stand beside text made here, as a literal does, so the let is a buffer of the frame; emit_stmt.nika puts a mixed choice (facts.mixed_choices) with nikaia_std::either_text::put_either(&keep, value), a new 6-line runtime helper in either_text.rs (Rust: Cow and lifetimes, for #557/#125) that moves owned text into the keep and leaves a view as it is, so no arm is copied (ADR-text-representation-v2 D7). Probe tests/compiler/tests/a_choice_of_made_text_and_a_lent_view_is_handed_back_from_the_keep.nika prints "1 1" and "[int  int] [ int int]" (if, match and local-view shapes); before: NK1343 "cannot return value referencing local variable full" (3 times on $NIKAIA_OLD). Lowered: fn core_suffix<'k>(s: &'k str, p: &str, __keep: &'k Keep) -> Option<&'k str> { let full = put_either(&__keep, if .. { either(format!(..)) } else { either(s) }); .. }.
Fixes: #3633
Tests: known defect committed first (failed: NK1343), moved by nikaia test --known; --both-settings filters a_choice_ (8), an_if_ (18), either_ (25), mixed_ (27), a_grown_lent (2), help_ (1), guard (72) all green; lower-std fixpoint; clippy clean; pre-push green incl. expectations (822)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: an if or match joining text made in the function and a lent view, whose view is handed back, now builds; the keep holds only the made text and copies neither arm (was rustc NK1343).
Issue: complete
Owner: none
Comment: #3338 #3633's fix is committed: an if/match joining an f-string and a lent view, handed back as a view, now builds without copying either arm.
Friction: none
Disk freed: none; target/nikaia-project-tests 4.2G, / 9.1G free of 252G, no new cache entry over 100 MB
Reviewed: a3e0139573249834629449a80567c8d0ab7092a5675fab1ef1b2a388ddca4c5c
Pushed: local c097abdcd026ea15e47d0b9699a3de5029cccb7d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
