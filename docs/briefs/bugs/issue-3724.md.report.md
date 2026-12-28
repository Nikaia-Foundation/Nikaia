Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/an_element_of_an_unlent_list_handed_back_by_value_is_refused.nika tests/compiler/tests/known/an_element_of_an_unlent_list_handed_back_by_value_is_refused.stderr tests/compiler/tests/an_element_of_an_unlent_list_handed_back_by_value_is_refused.nika tests/compiler/tests/an_element_of_an_unlent_list_handed_back_by_value_is_refused.stderr tests/compiler/tests/an_element_that_copies_or_is_viewed_is_handed_back_from_a_list.nika tests/compiler/tests/an_element_that_copies_or_is_viewed_is_handed_back_from_a_list.stdout
Commit: An element of a list that is not lent, handed back by value, is refused with NK1131
Body: Traced: check_core_a_lent_place_given_away (check_core_leaves.nika) refused an indexed element handed back only when the list was lent_here; a plain parameter list (emitted &[T]) or an owned local was never refused, and since text_tiers.nika hb_fn makes a nullable result a view only for self, the emitter wrote Some(*(&xs[1])) and rustc refused it (NK1343). The new check_core_leaves_an_owned_element_handed_back refuses it as NK1131 like xs.first() already is (Part I 5.3: Nikaia never copies behind your back), with a .clone() help (a list read out of a lock is judged under its Seen stamp), and for a type parameter the help names the T: Clone bound; elements that copy and results that are views still work (companion test).
Fixes: #3724
Tests: known test committed alone in 39fce871; known test failed on the unfixed compiler (NK1343) and was moved by nikaia test --known; nikaia test --both-settings --filter an_element_ 47 passed; lower-std over std and the compiler draws no new refusal, fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An element of a list that is not lent (a local list, or a parameter the function only reads) handed back by value where the result is no view is NK1131 with a .clone() help (T: Clone for a type parameter), not an internal compiler error.
Issue: complete
Friction: none; packages/parser-generator/nikaia.proofs is modified in the checkout by another session, not committed
Disk freed: none; target/nikaia-project-tests 2.0G, / 18G free, no new cache entry over 100 MB
Reviewed: 38ea3307d7da74071f706303fb460409b981727f96b1a7803b1f1c3764735484
Pushed: local 9fd23e301b4452885ec92118450c057d8a14578e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
