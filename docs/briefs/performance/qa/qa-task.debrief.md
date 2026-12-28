Result: done
Tests: the three red tests in `-p nikaia --test it` (text_made_in_place_is_lent_to_a_pattern, std_fs_takes_a_file_name_and_text_stands_there, push_str_takes_a_view_and_says_so), 3 passed, 0 failed; a scratch probe of the same shapes lowered and ran; full suite not run
Gate: green
Deviation: added the attribution lines by amending my own unpushed commit, after checking nothing else was staged, because the first commit lacked them
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Core | A change to how the emitter lowers a form must also update the Rust tests in `crates/nikaia/tests/it` that match the old text (search them for it, e.g. `format!(`); 6acd81d277 turned three red (2026-12-28).
