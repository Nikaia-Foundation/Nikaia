1. **Most time:** the `--both-settings --filter sync` runs. Nine async tests failed with "the settings disagree" in two runs and were green in a third, with the same binary. Checking them took 5 runs (about 6 turns). After that came the wait for the one build cycle.
2. **Looked up:** the probe's `Res` and cleanup shape, which I copied from the #2588 test. I also had to find `state.discarded` and the #2588 fix (`check_crossings_a_value_with_a_cleanup_made`), and `lends`/`check_core_args_lent` in `check_core_args.nika`. The brief could have named the #2588 commit as the closest earlier fix.
3. **Checks run:** the issue's probe plus variants b–f on HEAD, the fails-before run on `$NIKAIA_OLD`, one build cycle, the new test on both settings, the `cleanup` filter, the `sync` filter three times plus once on `$NIKAIA_OLD`, and pre-push. Wasted: the repeated `sync` runs. Also my first test draft used `keep_it(r: Res) -> Res { r }`, which is refused by design (NK1104), because a plain parameter that is handed back is lent.
4. **One change:** builder.md should say that "the settings disagree" on async tests in a filtered run under load is flaky: rerun once, then move on.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the kept-parameter check in `take`. The parameter is lent, and the value dies in the caller.
   - `broke I5`: the probe was not self-contained ("the same `Res` and cleanup") and had to be rebuilt from another report.
   - `knowledge: Lowering and lower-std | a call's argument at a lent parameter is a temporary that dies in the caller, so its cleanup's settle happens there.`
6. Traps for the next builder:
   - `Fact: Probes | fn f(r: T) -> T { r } returns a view of its argument (the parameter is lent); a probe that needs the value handed back writes keep r: T.`
   - `Fact: Core | tests/compiler --both-settings --filter sync can show async tests as "the settings disagree" under load; one rerun settles whether it is flaky.`
7. `Fact: none`
