1. **Cost:** Waiting cost the most time: the build and test cycles, and a pre-push stopped by its time limit after about 20 minutes. Reading `keeps.nika` (5,263 lines) for the cause cost the most context.
2. **Looked up:** where an arm's hand-on is judged (`an_arm_hands_on_what_it_binds`, `classify` and `reached_of` in `keeps.nika`), where `ref name` is decided (`parts_lent` in `check_compare.nika`, `check_gives_back_parts` in `check_references.nika`), and ADR-views-v5 D1.
3. **Checks:** I ran 13 probes before the fix, both new tests on the old and new binary, the filters `keeps`, `lends`, `arm`, `match` and `return`, clippy, fmt and pre-push.
   - Wasted: the stopped pre-push, the unit-test filter (it matched 0 tests), and one cycle started on source that `lower-std` had already refused. I ended that one with a broad `pkill -f`, which was risky in a shared checkout; only my own run was hit.
   - Gap: `keeps` and `lends` ran on step 1 only, and `expectations` ran only with both steps in.
4. **Brief change:** say that a full pre-push with compiler sources staged needs `run_in_background` with `timeout: 7200000`, once, over the last commit.
5. **Issue lacked:**
   - `knowledge: Core | The keep walk judges a match arm in an_arm_hands_on_what_it_binds (keeps.nika), and the checker decides ref bindings in parts_lent (check_compare.nika).`
   - Otherwise `complete`: the probe reproduced at once and the unknown cause was marked as unknown.
6. **Traps:**
   - `Fact: Core | A full pre-push with compiler sources staged runs all expectation tests (994 on 2026-12-23) and was stopped at about 20 minutes, so give it a 2-hour background timeout.`
   - `Fact: Core | Test and pre-push runs can rewrite the toolchain line of tests/compiler/nikaia.lock and examples/http/nikaia.lock; check git status and restore those files before committing.`
   - `Fact: Core | nikaia fmt on check_references.nika also re-indents old if heads, so drop those hunks before committing.`
7. **Same area next:**
   - `Fact: Keep walk and match arms | KeepsWalk.parts holds the declared type of each name an arm binds, Unknown when two bindings differ; keeps_place_type reads it (869c2ad8, 2026-12-22).`
   - `Fact: Keep walk and match arms | Run nikaia test --both-settings --filter with keeps (205 tests), lends (52), match (105) and arm (102, one red from #4427), 2026-12-22, runs at 869c2ad8 and 33ecb6cf.`
