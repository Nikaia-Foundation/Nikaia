Result: done
Files: crates/nikaia-std/src/compiler/check_arm_leaves.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arm_leaves.rs tests/compiler/tests/a_choice_of_fields_of_self_is_a_view_of_self.nika tests/compiler/tests/a_choice_of_fields_of_self_is_a_view_of_self.stdout
Commit: A choice whose arms are fields of a borrowed parameter is a view of it, for any type
Body: `lent_arms_handed_back` (check_arm_leaves.nika) lent an arm read through a borrowed parameter only when it was text; where the result is declared a view it now lends a place of any type, as `hands_back_a_view_of_the_subject` does for `self.p` alone. `fn f(self, c: bool) -> U from self { if c { self.p } else { self.q } }`, its `return if` and `match` forms and `fn pick(s: ref S, c: bool) -> U from s` no longer draw NK1104 + NK1131; a choice with an owned arm (`else { make(1) }`) still does.
Fixes: #1524
Tests: new a_choice_of_fields_of_self_is_a_view_of_self (--both-settings) green, failed on the unfixed binary (NK1104 + NK1131 for f, g, h; NK1104 for pick); tests/compiler --both-settings filters arms_ view_of lent choice handed: 412 passed, 0 failed; pre-push green (expectations 858 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fields of a borrowed `self` or parameter picked by `if` or `match` are handed back as a view of it for every type, not only text (#1524).
Issue: broke I7: the Found named `lent_arms_handed_back` without marking it traced or suspected (it was right); broke I5: its Needs (how a view type prints) was no dependency, as the supervisor's comment says
Friction: none
Disk freed: none (cache 1.7G, disk 48G free, no new entry over 100 MB)
Reviewed: 366f88b0ce7cc219a4c47e8042b2cacc5cb5a6eb4edfbf777ee8a4b4ca210072
Pushed: local 2468e7faf7623eed780fdeb47dcc74facdf85d30
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
