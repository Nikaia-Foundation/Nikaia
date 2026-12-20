1. The run was short, so nothing cost much. The biggest cost was finding the input file. The brief points at `docs/briefs/bugs/qa/…`, and `ls priority` failed first. I then read `docs/briefs/bugs/qa-input.txt`.
2. The brief's two input paths disagree with the Core facts line about `priority/qa-input.txt`. Putting the real path in the prompt would have saved a turn. I also had to know that the NK1383 fix is `.bytes.len()` or `is_empty()`. The warning's own help text gave that.
3. Checks run:
   - `nikaia test --filter a_map_of_made_keys`: green, and the only check that mattered.
   - `commit.nika` dry run and the real commit.
   - Skipped on purpose: `pre-push` and `fmt`, because only a test `.nika` changed, so they may have been owed.
   - Not run: a fails-before run, because the log already showed the failure.
4. The driver should write the real input path into the brief, `qa-input.txt` in the lane directory. The stale `priority/` mention should go.
5. `complete`. The log held the failing test and the NK1383 warning text.
6. Fact: Core | A new NK warning such as NK1383 (`len()` on text) turns a test red when it prints stderr or stdout from a subprogram's source. Fix the test source to use `.bytes.len()` or `is_empty()`. Never re-bless the output.
   Fact: Core | A test that writes a Nikaia program into a string needs the same warning-free forms inside that string, and in its own code.
7. Fact: none
