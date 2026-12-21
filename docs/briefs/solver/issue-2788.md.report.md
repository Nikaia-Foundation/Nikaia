Result: done
Body: nothing to build: the decision changed from (b) to variant (a) (#3574), and 92183315f "A throwing `mut self` method claims its type's rule before each call that may fail, so the rule is a fact at every entry (ADR-369 D2, D3)" (Fixes #3425) built it. tr_before_calls in type_rules.nika places marked rule asserts before each statement holding a call in a throwing `mut self` method, and prover_block in prover_walk.nika drops the ones where prover_calls_may_fail says no call can fail. The Found's own `swap_last` probe is pinned word for word in `a_call_that_fails_with_self_s_rule_broken_stops_at_the_claim_before_it`: the claim before `fail(n)` is refused, the claims before `pop`/`push` are dropped, `self.slots[3]` in `last` is proved from the rule, and under `--unproved-claims=warn` the run stops at the claim before `fail(n)` with "four slots". `a_throwing_mut_self_method_claims_its_rule_before_each_call_that_may_fail` pins the passing order. So this run adds no test and makes no commit
Pushed: none
Tests: target/fast/nikaia test --filter claim_before_it and --filter claims_its_rule_before_each_call in tests/compiler (HEAD fab5fbf11; the binary lacks only 49a6337c9, which changes tests only): both ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I13: the issue stayed open and was not re-scoped after its decision moved to (a) under #3574/#3425; its To build no longer matched any work left
Comment: #2788 Done on develop by 92183315f (Fixes #3425, variant (a) per #3574): rule asserts go in before each call in a throwing `mut self` method, and the prover drops the ones before calls that cannot fail. The swap_last probe of this issue is pinned in `a_call_that_fails_with_self_s_rule_broken_stops_at_the_claim_before_it` (claim before `fail(n)` refused, warn run stops with "four slots", `self.slots[3]` proved in `last`). No commit is left to carry `Fixes #2788`, so please close it as done.
Comment: #2518 #2788's mechanism is built (92183315f, #3425): the rule is a fact at every entry of Ring once each throwing `mut self` method proves its claims. The 2026-11-23 decision asks the #2518 test to show both orders (restore `slots` before the failing call, or make the call first).
Friction: none
Disk freed: none; target/nikaia-project-tests 1.1G, / 36G free of 252G; one cache entry over 100 MB is newer than the brief: rlib/df8bcfe6… 995 MB (the std rlib the two test runs built or touched)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff

Supervisor: accepted 2026-12-12. Nothing left to build; #2788 closed as done by 92183315f (#3425).
