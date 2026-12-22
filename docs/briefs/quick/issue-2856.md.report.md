Result: done
Files: none
Commit: none
Body: Nothing to build: "swap_remove" has been in SHEDS (crates/nikaia-compiler/src/keep.nika, lowered keep.rs line 185) since commit "An overwrite frees the buffer it replaced: ... and so does swap_remove (ADR-tether-v1 D12)" (Fixes #2858), which also added tests/compiler/tests/a_swap_remove_frees_the_buffer_it_takes.nika (the issue's probe, kept.swap_remove(0) once 64 are kept) and measured it 17,847,836 -> 291,092 bytes with dhat. No commit, so no Fixes #2856 lands; the issue needs closing by hand as done by that commit.
Fixes: none
Pushed: none
Tests: a_swap_remove_frees_the_buffer_it_takes passes on $NIKAIA_OLD (fa6d3e8f6). dhat peak (valgrind 3.22, nikaia build dev profile, 2026-12-21, fa6d3e8f6): swap_remove 344,848 B; the remove(0) twin 345,424 B; a_frame_keep_holds_buffers_whose_views_died (index overwrite) 345,424 B; all against 17.8 MB before the fix. All three shapes moved up by about 54 KB together since the fix commit's 291 KB figures, so the shift is common to all of them and not specific to swap_remove.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: rules-gap: no rule in docs/issues.md checks an issue against what is already on develop; this one is a duplicate of the swap_remove part of #2858, already fixed by its commit; the issue's path crates/nikaia-std/src/compiler/keep.nika is stale (now crates/nikaia-compiler/src/keep.nika)
Comment: #2856 Already fixed by the commit for #2858 ("An overwrite frees the buffer it replaced ... and so does swap_remove"): SHEDS holds "swap_remove", and tests/compiler/tests/a_swap_remove_frees_the_buffer_it_takes.nika is this issue's probe. It passes on fa6d3e8f6; dhat peak today is 344,848 B, the same as the remove(0) twin (345,424 B), against 17.8 MB before. Close as done.
Owner: none
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
Supervisor: 2026-12-21: accepted (already fixed by the commit for #2858; #2856 closed as done)
