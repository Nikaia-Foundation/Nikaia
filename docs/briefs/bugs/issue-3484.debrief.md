1. Most turns went to rebuilding the issue's probe. The issue only says "the same program as the probe above", and that program lives in the #3465 commit's test. I had to find that test and edit the catch arm in with `sed`. Finding a binary from before the fix also took two calls.
2. I looked up how a catch arm is written, and I had to find the #3465 test file. Grepping the tests turned up `a_catch_arm_naming_the_grammar_error_takes_only_it`, which led me to the commit that fixed it (402cc823a, #3483). A brief that said "#3483 is a sibling, fixed 2026-12-16" would have answered this in one turn.
3. Checks I ran:
   - the probe on HEAD and on a binary from before the fix;
   - the new test, with `--both-settings`;
   - `pre-push`;
   - the commit dry run.

   None were wasted. The `syntax.nika -- catch` lookup mostly returned unrelated text (section 2.1 on variables).
4. The driver should list, for each issue, the closed issues filed from the same `Found:` run (#3483 came from the same #3465 run). That would show a likely duplicate before any probing.
5. What the issue lacked:
   - `broke I5`: the probe isn't written out; it points to "the probe above" in another issue (#1824 rule).
   - `rules-gap`: no rule asks the driver to cross-link sibling issues filed from one run's `Found:` lines (#3483 and #3484 were the same defect in two shapes).
   - `knowledge: Probes | target/bins/<sha>/nikaia binaries older than a fix can be found with git merge-base --is-ancestor and used for the fails-before run.`
6. Facts for the next builder:
   - `Fact: Probes | An issue whose probe points to "the probe above" in another issue finds it in that issue's commit test (git show <sha> -- tests/compiler/tests/).`
   - `Fact: Core | For a fails-before run, pick a target/bins/<sha> binary older than the fixing commit (git merge-base --is-ancestor <sha> <fix>); $NIKAIA_OLD may already contain the fix.`
7. `Fact: none`
