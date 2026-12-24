Result: done
Files: tests/compiler/tests/a_cache_hit_does_not_hide_a_missing_proof.nika tests/compiler/tests/a_cache_hit_does_not_hide_a_missing_proof.stdout tests/compiler/tests/a_locked_build_with_missing_entries_searches_nothing.nika tests/compiler/tests/a_stale_trace_is_searched_again_under_search_unproved.stdout tests/compiler/tests/a_call_of_a_function_handing_back_the_proof_proves_the_start.stdout
Commit: tests: three proof-book tests ask what the cheap tier leaves to the engine, one names the root of NK1308's help
Body: Red before #4665 too. Two asked `a + 1 > 1`, which the cheap tier proves without an entry since #4428, so nothing could be missing; they now ask the sum of twelve signs. The third counts 11 entries, not 7, since the cheap tier stops at 64 branches (b11312ff59). The fourth expected `dir.join` where the help says `root.join` (fa6d3e8f66).
Part: #4665
Changelog: none
Reviewed: 0308472563616fa53271dc727010babc978581c4f73c225e43238b200b045fb3
Pushed: local f6f04dfc59214fe0b16dd609d0c80ae172784940
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
