Result: partial
Files: tests/compiler/tests/grammar_a_cut_failure_wins_over_a_farther_try.nika tests/compiler/tests/grammar_a_cut_failure_wins_over_a_farther_try.stdout
Commit: tests: a cut's failure wins over a farther try before it, behind a key, in a list and after another cut
Body: On the lane: only the test that finishes #1413. #2624 is built in two halves that wait for the owner's merge: winnow-grammar pull request 96 (Diagnostics::refusal, ParseError::decided, merge prefers them; and a second defect met on the way, a cut failure in a stream item counted its item's start twice in every parse_<rule>_slice and under Diagnose::Eager, 19 for 10), and the local branch wip/2624-refusal-wins (189dd26def, emitter, lowered files, two new tests, one re-recorded), which does not build on today's pin.
Fixes: #1413
Pushed: local b000548d54
Tests: lane commit: its test under both settings, pre-push. winnow-grammar: workspace suite with rayon, test-edges, clippy, doc, and the pull request's checks, all green. Nikaia branch built against that revision: the issue's probe prints "the field `b` is missing at line 1, column 5"; all 161 tests matching grammar (one re-recorded: it lost an unrelated "also possible here" note), stream, parser_, until, rule_, _fold, the json package, clippy, lower-std fixpoint, pre-push with 1101 expectations green. Both new programs give the wrong error on the unfixed compiler. yaml's test bounds fails (109 operations printed, 107 expected, line 2249), and fails the same on the unmodified HEAD binary. crates/nikaia/tests/it was not run.
Gate: green
Deviation: item 2 (name a guard by its rule, not its text) not built: ADR-grammar-syntax-v1 D14 and Part II say the message names the text given or the condition as written; a grammar that wants a name writes if(cond, "a character").
Found: none
Needs: owner merges winnow-grammar pull request 96 (branch claude/action-refusal-wins); then cherry-pick wip/2624-refusal-wins (189dd26def) together with the pin moved to that merge (Cargo.toml, crates/unsafe/task-block/Cargo.toml, Cargo.lock) in one commit, which says Fixes #2624
Changelog: none
Issue: wrong I7: the suspected cause holds, but "the emitter clearing the recorded failures" is only half a fix, since a stream keeps earlier steps' records outside the context; broke I6: item 2 asks against ADR-grammar-syntax-v1 D14 without naming it; the refusal's rule is ADR-grammar-typed-read-v2 D5, not v1 D3
Comment: #2624 Built, waits for the owner's merge of https://github.com/keywan-ghadami/winnow-grammar/pull/96. An action's refusal now wins over any failure recorded before it, in memory and in a stream; the Nikaia side (members refusals and a throw after a cut) is ready on the local branch wip/2624-refusal-wins, tested against that revision: the probe prints "the field b is missing at line 1, column 5". Item 2 is not built: ADR-grammar-syntax-v1 D14 decides that a guard without a text is named by its condition as written.
Comment: #1413 Holds on today's pin (f148143): the yaml probe "k: !e!foo x" reports 1:10 with the guard's message. The missing Nikaia test is committed and closes the issue.
Friction: testing a new winnow-grammar revision needs a second worktree with a cold build (about 25 minutes), since the shared checkout may not carry a pin that is off main; lower-std of an older binary there silently lowers the main checkout instead unless NIKAIA_SYSROOT is set
Disk freed: worktree /tmp/issue-2624/wt and winnow-grammar/target removed; 8.2G in target/nikaia-project-tests, 21G free
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
Supervisor: 2026-12-24: accepted; #1413 is done, #2624 is blocked by winnow-grammar pull request 96 (owner merges), its Nikaia commit is kept in waiting-2624.patch; item 2 stays unbuilt by ADR-grammar-syntax-v1 D14
