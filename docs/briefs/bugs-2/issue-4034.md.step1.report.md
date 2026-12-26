Result: done
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_match_on_a_for_mut_element_changes_a_part.nika tests/compiler/tests/a_match_on_a_for_mut_element_changes_a_part.stdout tests/compiler/tests/a_match_on_a_for_mut_element_left_without_its_part_is_refused.nika tests/compiler/tests/a_match_on_a_for_mut_element_left_without_its_part_is_refused.stderr
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: a match over a whole for mut element or let mut view changes its parts in place, as over a mut parameter
Body: The checker took the element for a lent let (lent_lets), so its arms bound views: a part handed to a mut parameter or a keeper drew NK1102, and one changed in place was moved out of the element (NK1343). Part I 3.3 and ADR-views-v5 D23, D25, D28 give the element the rules of a mut parameter; check_core_flow_a_mut_element makes it the match's mut subject, and a part taken out and not given back before the block ends is NK2108. Met on the way to #4034.
Part: #4034
Changelog: A match over a whole for mut element, or over a let mut view, changes the parts its arms bind in place, hands them to a mut parameter, or takes them out and gives them back (was NK1102 or a rustc error)
Reviewed: 7c78fcbdbdab7b83e82f955c71905e7bb9cf6808c3237a1be1739c273212a091
Pushed: local db2b2ba9900ce597fadab66dc78c4637b214a054
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
