Result: done
Files: none
Commit: none
Body: already fixed on develop by 162108842 "An indexed write to a list is Rust's own xs[i] = v" (Fixes #3807): emit_stmt.nika emit_stmt_assign_index writes a list's element as (BASE)[index::at(i)] = v on the list_indices fact; a map's key and a fixed array keep index::set by design (rustc's unconditional_panic on a constant past a fixed array's end). Already pinned by tests/compiler/tests/a_list_write_is_rusts_own_index.nika, which lowers a Vec, Array run, constant index, nested list, field, narrowed T? and prints every index::set line: today only put_fixed and put_key keep it; docs/generated-code.md rows 85-86 and 127 mark the replacement (52 Ir on a Vec, 58 on a List at opt-level 0). No new test or commit needed.
Pushed: none
Tests: a_list_write_is_rusts_own_index --both-settings on $NIKAIA_OLD (HEAD 0db1a5162 build): ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I13: filed after #3807's fix had already landed (the Found quotes the pre-#3807 figures 67/74 Ir), so it was stale when filed
Owner: none
Comment: #3770 Already fixed by 162108842 "An indexed write to a list is Rust's own xs[i] = v" (Fixes #3807) and pinned by tests/compiler/tests/a_list_write_is_rusts_own_index.nika (green on HEAD 0db1a5162); a map key and a fixed array keep index::set on purpose. Close as fixed.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.5G, / 11G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9

Supervisor: 2026-12-21: accepted: already fixed by 162108842 (#3807); #3770 commented and closed as completed.
