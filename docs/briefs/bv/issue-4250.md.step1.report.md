Result: done
Files: packages/logic/tests/a_bv_bit_atom_is_decided_by_the_sat_core.stdout packages/logic/tests/a_bv_equality_of_constants_is_answered.stdout packages/logic/tests/a_bv_sat_model_is_checked_by_words.stdout packages/logic/tests/a_bv_script_over_the_bound_is_unknown.stdout
Commit: logic tests: re-record the bv expectations for the strategy table under a step budget
Body: The four bv tests were recorded on queue/bv before "logic: the strategy table holds only under a step budget" turned the table off at steps=0; on develop they print the same answers (proved/refused alike) with the search's suffix instead of walk's (refuted 1/walk -> refuted 3, proved 102/walk+pre:l2f0 -> proved 0/pre:l2f0). Red on HEAD before this commit.
Changelog: none
Part: #4250
Reviewed: 920fcc8bd56bd1e9df16a201c40aea4a95ee1fbf44f580e1ac39a557408a19c1
Pushed: local bc257a81288110c31d77acfe43d4586e5133116a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
