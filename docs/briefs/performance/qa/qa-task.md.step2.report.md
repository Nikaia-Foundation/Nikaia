Result: done
Files: crates/nikaia/tests/it/selfhosting_defects.rs
Commit: The list-element view test keeps an unprovable list, since the lowering now proves a file's indices as the ledger does
Body: after the lowering's proof stopped reading the file beside itself, v[0] of a list every caller fills is proven and written as proven::read; the test now also passes lists built in a loop so index::get and its .as_ref() form are still exercised.
Pushed: local 2de778fcf892ba9c83d8e46e2363a130b5b6a471
Tests: it selfhosting_defects::a_list_element_past_a_jump_is_a_view_in_a_typed_let_and_an_argument passes (failed on HEAD)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 7b97915518dcedafbe194de3252f6a738ea5bd48b21338650cd5623ae2ae72dc
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
