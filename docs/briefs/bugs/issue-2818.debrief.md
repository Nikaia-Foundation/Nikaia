1. **Most turns:** writing the expected output of the new test. `--bless` with `--filter` did not create the missing `.stderr`, so I had to cut it out of the failing output by hand and check its trailing newline. That took three turns. Finding the fix was quick: a single `git log | grep` on the topic.
2. **Looked up:** nothing in the ADRs or the language. The brief could have said that the issue's probe already passes at HEAD, or that a sibling test exists (`a_name_built_into_a_list_a_keeper_takes_is_moved`, from issue #2631).
3. **Checks run:**
   - Binary age against HEAD.
   - The issue's probe; it passed.
   - The probe with `work.clone()` in the list.
   - The new test under `--both-settings`, and `pre-push`.
   - The `commit.nika` dry run.
   - Wasted: the first `--bless` run, and a scan of `target/bins` for a binary older than the fix (there was none).
4. **Biggest saving:** the driver could run the Found's probe on HEAD before it writes the brief, and mark the issue "already passes, pin only".
5. **What the issue lacked:**
   - `wrong I7`: the issue suspects `check_core_stmt.nika` (`mixed_leaves`/`either_bindings`); the fix was in the late walk of `text_tiers.nika`.
   - `rules-gap`: no rule asks the issue to name a sibling test or the issue whose fix covers it.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless --filter NAME does not create the .stderr/.stdout of a new test program; write it from the failing output (sed from 'error[' to the help line, plus one trailing newline).`
   - `Fact: Probes | target/bins holds only recent driver binaries, so a fails-before run of a fix older than a few days needs a cold build; say so under Tests: instead.`
7. `Fact: none`
