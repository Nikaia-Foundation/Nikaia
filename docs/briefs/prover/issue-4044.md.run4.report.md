Result: partial; left: item 3 (most_facts_again goes, +16.9 % alone, waits for D5/D1), item 4 (the rounds that stand until D5), item 5 (callgrind as in #4013, carries Fixes #4044)
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-prover-graph-v1.md tests/compiler/tests/a_site_is_asked_once_for_the_check_and_the_lowering.nika tests/compiler/tests/a_site_is_asked_once_for_the_check_and_the_lowering.stdout
Commit: A walk's book misses are searched once, not by walking the body again (ADR-prover-graph-v1 D5a)
Body: bp_walk_adopted and bp_pre_walks, when the book-alone walk is not adopted, search its trail's misses once (proofs_search_left, BP_SEARCH_LEFT 2, through proofs_ask_as) and keep that walk when no search proved one; only a search that proves walks the body again. WALK_VERSION 10.9. ADR D5a records the supervisor's #4542 decision (a). The test counts book.left on a stale check: searched once 1, normal forms lost 0, and the same report as the adopted walk.
Part: #4044
Tests: a_site_is_asked_once_for_the_check_and_the_lowering (both settings; failed on the unfixed compiler: searched once 0), a_traced_walk_is_adopted_and_loses_no_proof, a_stale_trace_is_searched_again_under_search_unproved, a_bounds_trace_line_leaves_the_verdicts ok; packages/logic sv_simplex cold build: report byte-identical (2,383 proved / 2,094 checked), book.search 400 and walk.ask 548,738 unchanged; a stale pick probe 622 -> 422 asks
Gate: green
Deviation: a single searching walk per body, read literally, searched 20,969 questions against 400 on packages/logic sv_simplex (the book-alone walk keeps the book's answers), so the misses of the book-alone walk are searched instead, as D5a says
Found: none
Needs: ADR-prover-graph-v1 D5 and D1 built, which items 3 and 4 wait for (item 3 measured +16.9 % alone)
Changelog: Bounds: a body whose kept walk is stale no longer walks again when the book's misses prove nothing new; each missing question is searched once (ADR-prover-graph-v1 D5a)
Issue: wrong I7: the "second walk" doubling the 47 G of #4013 is not a pair per body: in #4013's cold measure all 3,830 bodies took one adopted walk; the second walk runs only for a stale trace, where it is now replaced by one search of the misses
Owner: none
Comment: #4012 #4044 item 1 built as ADR-prover-graph-v1 D5a (book-alone walk, then its misses searched once; body walked again only when a search proves); items 3-5 left for D5/D1
Friction: none
Disk freed: none; target/nikaia-project-tests 1.7G, / 8.6G free of 252G, no new cache entry over 100 MB
Reviewed: 3358df90aa0bb925337679e65dc8851fa43b6b966a19155496badcb29f0cd4b1
Pushed: local b76857f2b311b90742135504829556f14a4a6a67
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-21: accepted as partial. Item 1 stands as D5a; items 2-5 stay on #4044 (ready): they are D5's own work, not a wait for another issue (D1 is built, #4042 closed). The next run starts from D5a and settles the rounds of item 4 on the worklist before `most_facts_again` goes.
